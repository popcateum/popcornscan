use super::{Node, hex, number};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use std::time::Duration;
use tokio::time::sleep;

pub(super) struct Event {
    kind: &'static str,
    position: i32,
    pubkey: String,
    withdrawal: String,
    amount: i64,
    request_index: Option<i64>,
}

pub(super) fn parse(body: &Value) -> Result<Vec<Event>> {
    let mut events = Vec::new();
    let legacy = body["deposits"]
        .as_array()
        .context("missing beacon block deposit list")?;
    for (i, entry) in legacy.iter().enumerate() {
        events.push(event("beacon", i, &entry["data"], None)?);
    }
    if let Some(requests) = body
        .get("execution_requests")
        .or_else(|| body.get("parent_execution_requests"))
    {
        for (i, d) in requests["deposits"]
            .as_array()
            .context("missing execution deposit request list")?
            .iter()
            .enumerate()
        {
            events.push(event("request", i, d, Some(number(&d["index"])?))?);
        }
    }
    Ok(events)
}

fn event(kind: &'static str, i: usize, d: &Value, request_index: Option<i64>) -> Result<Event> {
    Ok(Event {
        kind,
        position: i32::try_from(i + 1)?,
        pubkey: hex(&d["pubkey"], 48)?,
        withdrawal: hex(&d["withdrawal_credentials"], 32)?,
        amount: number(&d["amount"])?,
        request_index,
    })
}

pub(super) async fn insert(conn: &mut PgConnection, slot: i64, events: &[Event]) -> Result<()> {
    for batch in events.chunks(500) {
        let mut q: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO deposits(slot,kind,position,pubkey,withdrawal_credentials,amount_gwei,request_index) ",
        );
        q.push_values(batch, |mut b, d| {
            b.push_bind(slot)
                .push_bind(d.kind)
                .push_bind(d.position)
                .push_bind(&d.pubkey)
                .push_bind(&d.withdrawal)
                .push_bind(d.amount)
                .push_bind(d.request_index);
        });
        q.push(" ON CONFLICT(slot,kind,position) DO NOTHING");
        q.build().execute(&mut *conn).await?;
    }
    Ok(())
}

async fn fill_one(db: &PgPool, node: &Node) -> Result<bool> {
    let mut tx = db.begin().await?;
    let next: Option<(i64, String)> = sqlx::query_as(
        "SELECT b.slot,b.block_root FROM deposit_backfill q JOIN blocks b USING(slot)
        WHERE q.retry_after<=now() ORDER BY b.slot DESC LIMIT 1 FOR UPDATE OF b SKIP LOCKED",
    )
    .fetch_optional(&mut *tx)
    .await?;
    let Some((slot, root)) = next else {
        return Ok(false);
    };
    let fetch = async {
        let data = node.get(&format!("/eth/v2/beacon/blocks/{root}")).await?;
        let msg = &data["message"];
        ensure!(
            number(&msg["slot"])? == slot,
            "backfill body slot differs from canonical slot"
        );
        let events = parse(&msg["body"])?;
        let contents = super::contents::Contents::parse(&data, events.len());
        Ok::<_, anyhow::Error>((events, contents))
    }
    .await;
    match fetch {
        Ok((events, contents)) => {
            contents.save(&mut tx, &root).await?;
            insert(&mut tx, slot, &events).await?;
            sqlx::query("DELETE FROM deposit_backfill WHERE slot=$1")
                .bind(slot)
                .execute(&mut *tx)
                .await?;
        }
        Err(error) => {
            eprintln!("Deposit backfill at slot {slot}: {error:#}");
            sqlx::query(
                "UPDATE deposit_backfill SET retry_after=now()+interval '10 minutes' WHERE slot=$1",
            )
            .bind(slot)
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(true)
}

// Migrations enqueue existing blocks that need additional body data.
pub(super) async fn backfill(db: PgPool, node: Node) {
    loop {
        match fill_one(&db, &node).await {
            Ok(true) => sleep(Duration::from_millis(50)).await,
            Ok(false) => {
                if matches!(
                    sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM deposit_backfill)")
                        .fetch_one(&db)
                        .await,
                    Ok(false)
                ) {
                    return;
                }
                sleep(Duration::from_secs(60)).await;
            }
            Err(e) => {
                eprintln!("Deposit backfill: {e:#}");
                sleep(Duration::from_secs(30)).await;
            }
        }
    }
}
