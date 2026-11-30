use super::{Node, number};
use anyhow::{Context, Result, ensure};
use reqwest::StatusCode;
use serde_json::Value;
use sqlx::PgPool;

struct Balances {
    voted: i64,
    eligible: i64,
}

async fn lighthouse(node: &Node, epoch: i64) -> Result<Option<Balances>> {
    let path = |e| format!("/lighthouse/validator_inclusion/{e}/global");
    let Some(epoch_state) = node.optional(&path(epoch)).await? else {
        return Ok(None);
    };
    let Some(next_state) = node.optional(&path(epoch + 1)).await? else {
        return Ok(None);
    };
    Ok(Some(Balances {
        voted: number(&next_state["previous_epoch_target_attesting_gwei"])?,
        eligible: number(&epoch_state["current_epoch_active_gwei"])?,
    }))
}

fn prysm_balances(response: &Value, epoch: i64) -> Result<Option<Balances>> {
    ensure!(
        number(&response["epoch"])? == epoch + 1,
        "Prysm returned a different participation epoch"
    );
    if !response["finalized"]
        .as_bool()
        .context("missing Prysm finality indicator")?
    {
        return Ok(None);
    }
    // Prysm replays to the last slot of the requested epoch. Its previous-epoch
    // fields count the target votes and active balance for the epoch we store.
    let p = &response["participation"];
    Ok(Some(Balances {
        voted: number(
            p.get("previous_epoch_target_attesting_gwei")
                .unwrap_or(&p["previousEpochTargetAttestingGwei"]),
        )?,
        eligible: number(
            p.get("previous_epoch_active_gwei")
                .unwrap_or(&p["previousEpochActiveGwei"]),
        )?,
    }))
}

// Both Prysm-native APIs return a top-level epoch and participation object.
async fn prysm_response(node: &Node, path: &str) -> Result<Option<Value>> {
    let response = node
        .http
        .get(format!("{}{path}", node.url))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| e.without_url())
        .context("GET Prysm participation")?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let body = response
        .error_for_status()
        .map_err(|e| e.without_url())?
        .json::<Value>()
        .await
        .map_err(|e| e.without_url())?;
    Ok(Some(body))
}

async fn prysm(node: &Node, epoch: i64, following_end_slot: i64) -> Result<Option<Balances>> {
    let path = format!("/prysm/v1/validators/{following_end_slot}/participation");
    if let Some(body) = prysm_response(node, &path).await? {
        return prysm_balances(&body, epoch);
    }
    let legacy = format!("/eth/v1alpha1/validators/participation?epoch={}", epoch + 1);
    match prysm_response(node, &legacy).await? {
        Some(body) => prysm_balances(&body, epoch),
        None => Ok(None),
    }
}

pub(super) async fn collect_participation(pool: &PgPool, node: &Node) -> Result<bool> {
    // E's last target votes may arrive during E+1. Its last slot is immutable
    // once the checkpoint at the start of E+2 has been finalized.
    let candidate: Option<(i64,i64)> = sqlx::query_as("SELECT epoch, end_slot + slots_per_epoch FROM epochs CROSS JOIN chain_state
        WHERE participation_rate IS NULL AND epoch < finalized_epoch - 1
          AND epoch >= current_slot / slots_per_epoch - (86400 / (slots_per_epoch * seconds_per_slot))
        ORDER BY epoch DESC LIMIT 1").fetch_optional(pool).await?;
    let Some((epoch, following_end_slot)) = candidate else {
        return Ok(false);
    };
    let balances = match lighthouse(node, epoch).await? {
        Some(b) => Some(b),
        None => prysm(node, epoch, following_end_slot).await?,
    };
    let Some(Balances { voted, eligible }) = balances else {
        return Ok(false);
    };
    ensure!(
        eligible > 0 && voted <= eligible,
        "invalid participation totals"
    );
    sqlx::query(
        "UPDATE epochs SET voted_gwei=$2,eligible_gwei=$3,participation_rate=$4 WHERE epoch=$1",
    )
    .bind(epoch)
    .bind(voted)
    .bind(eligible)
    .bind(voted as f64 * 100.0 / eligible as f64)
    .execute(pool)
    .await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn prysm_v7_uses_a_finalized_state_id_and_previous_epoch_balance() -> Result<()> {
        use axum::{Json, Router, routing::get};
        let next = json!({"epoch":"65","finalized":true,"participation":{
            "current_epoch_target_attesting_gwei":"1984000000000",
            "previous_epoch_active_gwei":"2048000000000","previous_epoch_target_attesting_gwei":"2048000000000"
        }});
        let app = Router::new().route(
            "/prysm/v1/validators/2111/participation",
            get(async move || Json(next)),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let node = Node {
            http: reqwest::Client::new(),
            url: format!("http://{}", listener.local_addr()?),
        };
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let b = prysm(&node, 64, 2111).await?.unwrap();
        assert_eq!(b.eligible, 2_048_000_000_000);
        assert_eq!(b.voted, b.eligible);
        server.abort();
        Ok(())
    }

    #[test]
    fn prysm_requires_the_finalized_following_epoch() -> Result<()> {
        let mut response = json!({
            "epoch": "10", "finalized": true, "participation": {
                "currentEpochTargetAttestingGwei": "1984000000000",
                "previousEpochTargetAttestingGwei": "1664000000000",
                "previousEpochActiveGwei": "2048000000000"
            }
        });
        let balances = prysm_balances(&response, 9)?.unwrap();
        assert_eq!(balances.voted, 1_664_000_000_000);
        assert_eq!(balances.eligible, 2_048_000_000_000);
        assert!(prysm_balances(&response, 10).is_err());
        response["finalized"] = json!(false);
        assert!(prysm_balances(&response, 9)?.is_none());
        Ok(())
    }
}
