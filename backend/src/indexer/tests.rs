use super::*;
use axum::{
    Json, Router,
    extract::{OriginalUri, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
};

fn root(id: i64) -> String {
    format!("0x{id:064x}")
}

async fn mock_node(
    State(scenario): State<Arc<AtomicU8>>,
    OriginalUri(uri): OriginalUri,
) -> Response {
    let version = scenario.load(Ordering::Relaxed);
    if version == u8::MAX {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let chain: &[(i64, i64)] = match version {
        0 => &[(100, 100), (101, 101), (103, 103), (105, 105)],
        1 => &[(100, 100), (101, 101), (104, 204), (105, 205)],
        4 => &[(399, 399)],
        5 => &[(400, 400)],
        _ => &[(100, 100), (101, 101), (104, 204), (105, 205), (106, 206)],
    };
    let path = uri.path();
    let data = if path.ends_with("/beacon/genesis") {
        json!({"genesis_validators_root":root(if path.starts_with("/other/"){43}else{42}), "genesis_time":"1000"})
    } else if path.ends_with("/config/spec") {
        json!({"SLOTS_PER_EPOCH":"4", "SECONDS_PER_SLOT":"12"})
    } else if path.ends_with("/finality_checkpoints") {
        json!({"finalized":{"epoch":"25"}})
    } else if path.ends_with("/validators") {
        let rows: Vec<_> = (0..502).map(|n| json!({
            "index":n.to_string(),"balance":"32000000001","status":if n<500 {"active_ongoing"} else {"pending_queued"},
            "validator":{"effective_balance":"32000000000","pubkey":format!("0x{n:096x}"),
                "withdrawal_credentials":root(n),"activation_epoch":"0","exit_epoch":if version<3 && n==501 {"invalid"} else {"18446744073709551615"},"slashed":false}
        })).collect();
        json!(rows)
    } else if path.starts_with("/lighthouse/") {
        json!({"current_epoch_active_gwei":"100","previous_epoch_target_attesting_gwei":"99"})
    } else {
        let id = path.rsplit('/').next().unwrap();
        let idx = match id {
            "head" => Some(chain.len() - 1),
            "finalized" => Some(0),
            _ => chain
                .iter()
                .position(|&(slot, hash)| slot.to_string() == id || root(hash) == id),
        };
        let Some(i) = idx else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let (slot, hash) = chain[i];
        let header = json!({"slot":slot.to_string(),"proposer_index":"0","parent_root":root(if i>0 {chain[i-1].1} else {99}),"state_root":root(hash+1000)});
        if path.contains("/headers/") {
            json!({"canonical":true,"root":root(hash),"header":{"message":header}})
        } else if path.contains("/blocks/") {
            if version == 2 && slot == 106 {
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
            let mut block = header;
            let pubkey = format!("0x{hash:096x}");
            let legacy = json!({"data":{"pubkey":pubkey,"withdrawal_credentials":root(1),"amount":"32000000000"}});
            let request = json!({"pubkey":pubkey,"withdrawal_credentials":root(2),"amount":"1000000000","index":hash.to_string()});
            block["body"] = json!({"deposits":[legacy], "execution_requests":{"deposits":[request]}, "attestations":[{}],"execution_payload":{"block_number":"333","block_hash":root(333),"transactions":["0x01","0x02"]}});
            block["body"]["graffiti"] = json!("0x506f7000");
            block["body"]["voluntary_exits"] = json!([]);
            json!({"message":block, "signature":format!("0x{hash:0192x}")})
        } else {
            return StatusCode::NOT_FOUND.into_response();
        }
    };
    Json(json!({"data":data})).into_response()
}

// Run against an isolated PostgreSQL server: DATABASE_URL=... cargo test live_indexer -- --ignored
#[sqlx::test]
#[ignore = "requires a PostgreSQL server with permission to create a temporary test database"]
async fn live_indexer(pool: PgPool) -> Result<()> {
    sqlx::query("INSERT INTO chain_state(id,network,mode) VALUES(1,'Fixture','live')")
        .execute(&pool)
        .await?;
    let version = Arc::new(AtomicU8::new(0));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let node = Node {
        http: Client::new(),
        url: format!("http://{}", listener.local_addr()?),
    };
    let router = Router::new()
        .fallback(mock_node)
        .with_state(version.clone());
    let server = tokio::spawn(async {
        axum::serve(listener, router).await.unwrap();
    });
    let spec = Spec {
        genesis_root: root(42),
        genesis_time: 1000,
        epoch_size: 4,
        slot_seconds: 12,
    };
    index_batch(&pool, &node, &spec, 6).await?;
    let counts = || {
        sqlx::query_as::<_, (i64, i64)>(
            "SELECT count(*),count(*) FILTER(WHERE status='skipped') FROM blocks",
        )
        .fetch_one(&pool)
    };
    assert_eq!(counts().await?, (6, 2));
    let payload: (i64, i64) =
        sqlx::query_as("SELECT execution_block_number,transactions FROM blocks WHERE slot=101")
            .fetch_one(&pool)
            .await?;
    assert_eq!(payload, (333, 2));
    let deposit_count =
        || sqlx::query_scalar::<_, i64>("SELECT count(*) FROM deposits").fetch_one(&pool);
    assert_eq!(deposit_count().await?, 8);
    let first: Vec<(String, i64, Option<i64>)> = sqlx::query_as(
        "SELECT kind,amount_gwei,request_index FROM deposits WHERE slot=105 ORDER BY kind",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        first,
        vec![
            ("beacon".into(), 32000000000, None),
            ("request".into(), 1000000000, Some(105))
        ]
    );
    version.store(1, Ordering::Relaxed);
    index_batch(&pool, &node, &spec, 6).await?;
    assert_eq!(counts().await?, (6, 2));
    let archived: Vec<i64> = sqlx::query_scalar("SELECT slot FROM forked_blocks ORDER BY slot")
        .fetch_all(&pool)
        .await?;
    assert_eq!(archived, vec![103, 105]);
    // The old and replacement blocks at the same slot must retain different signatures.
    let signatures: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT status,explorer_blocks.graffiti_text,fields->>'signature' FROM explorer_blocks
         JOIN block_contents USING(block_root) WHERE slot=105 ORDER BY status",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        signatures,
        vec![
            ("forked".into(), "Pop".into(), format!("0x{:0192x}", 105)),
            ("proposed".into(), "Pop".into(), format!("0x{:0192x}", 205))
        ]
    );
    assert_eq!(deposit_count().await?, 8);
    let retained: Vec<i64> =
        sqlx::query_scalar("SELECT request_index FROM deposits WHERE kind='request' ORDER BY slot")
            .fetch_all(&pool)
            .await?;
    assert_eq!(retained, vec![100, 101, 204, 205]);
    // Replaying an old block also restores its metadata and preserves existing deposit rows.
    sqlx::query("DELETE FROM deposits WHERE slot=101 AND kind='request'")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO deposit_backfill(slot) VALUES(101)")
        .execute(&pool)
        .await?;
    deposit_events::backfill(pool.clone(), node.clone()).await;
    assert_eq!(deposit_count().await?, 8);
    version.store(2, Ordering::Relaxed);
    assert!(index_batch(&pool, &node, &spec, 6).await.is_err());
    let last: i64 = sqlx::query_scalar("SELECT current_slot FROM chain_state")
        .fetch_one(&pool)
        .await?;
    assert_eq!(last, 105);
    assert_eq!(deposit_count().await?, 8);
    assert!(registry::snapshot(&pool, &node, 12).await.is_err());
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM validators")
        .fetch_one(&pool)
        .await?;
    assert_eq!(total, 0);
    version.store(3, Ordering::Relaxed);
    index_batch(&pool, &node, &spec, 6).await?;
    assert_eq!(counts().await?, (7, 2));
    registry::snapshot(&pool, &node, 12).await?;
    let snapshot: (i64, i64, i64) = sqlx::query_as(
        "SELECT validator_snapshot_slot,active_validators,pending_validators FROM chain_state",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(snapshot, (100, 500, 2));
    sqlx::query("INSERT INTO epochs(epoch,start_slot,end_slot,timestamp) VALUES(23,92,95,2104),(24,96,99,2152)")
        .execute(&pool)
        .await?;
    assert!(collect_participation(&pool, &node).await?);
    let pending_rate: Option<f64> =
        sqlx::query_scalar("SELECT participation_rate FROM epochs WHERE epoch=24")
            .fetch_one(&pool)
            .await?;
    assert!(pending_rate.is_none());
    let rate: f64 = sqlx::query_scalar("SELECT participation_rate FROM epochs WHERE epoch=23")
        .fetch_one(&pool)
        .await?;
    assert_eq!(rate, 99.);
    let wrong_network = Spec {
        genesis_root: root(47),
        ..spec
    };
    assert!(index_batch(&pool, &node, &wrong_network, 6).await.is_err());

    // The checkpoint at slot 400 is one hour after the snapshot at slot 100.
    // A skipped checkpoint slot can leave the finalized block one slot short.
    sqlx::query("UPDATE chain_state SET finalized_epoch=100, current_slot=408 WHERE id=1")
        .execute(&pool)
        .await?;
    for (scenario, expected_slot) in [(4, 100), (5, 400)] {
        version.store(scenario, Ordering::Relaxed);
        registry::snapshot(&pool, &node, spec.slot_seconds).await?;
        let saved: i64 =
            sqlx::query_scalar("SELECT validator_snapshot_slot FROM chain_state WHERE id=1")
                .fetch_one(&pool)
                .await?;
        assert_eq!(saved, expected_slot);
    }
    server.abort();
    Ok(())
}

#[sqlx::test]
#[ignore = "requires an isolated PostgreSQL server and loopback Beacon endpoints"]
async fn runtime_switch_resumes_indexing(pool: PgPool) -> Result<()> {
    use crate::admin_settings::operation;
    sqlx::query("INSERT INTO chain_state(id,network,mode) VALUES(1,'Runtime fixture','live')")
        .execute(&pool)
        .await?;
    let mut servers = tokio::task::JoinSet::new();
    let mut urls = Vec::new();
    let second = Arc::new(AtomicU8::new(3));
    for scenario in [Arc::new(AtomicU8::new(0)), second.clone()] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        urls.push(format!("http://{}", listener.local_addr()?));
        let app = Router::new().fallback(mock_node).with_state(scenario);
        servers.spawn(async move { axum::serve(listener, app).await.unwrap() });
    }
    let original = Node {
        http: Client::new(),
        url: urls[0].clone(),
    };
    index_batch(&pool, &original, &Spec::load(&original).await?, 6).await?;
    for (alias, url) in [("first", &urls[0]), ("next", &urls[1])] {
        operation(
            &pool,
            "owner",
            "register_rpc",
            &json!({"alias":alias,"url":url}),
        )
        .await?;
    }
    assert!(
        operation(
            &pool,
            "owner",
            "register_rpc",
            &json!({"alias":"wrong-chain","url":format!("{}/other",urls[1])})
        )
        .await
        .is_err()
    );
    operation(
        &pool,
        "owner",
        "update_indexer",
        &json!({"rpc":"first","expectedRevision":1}),
    )
    .await?;
    servers.spawn(run(pool.clone()));
    async fn wait_for(db: &PgPool, alias: &str, height: i64, failed: bool) -> Result<()> {
        tokio::time::timeout(Duration::from_secs(20), async {
            loop {
                if sqlx::query_scalar::<_, bool>(
                    "SELECT EXISTS(SELECT FROM beacon_runtime_status a JOIN chain_state s USING(id)
                    WHERE a.rpc=$1 AND (a.error IS NOT NULL)=$3 AND s.current_slot=$2)",
                )
                .bind(alias)
                .bind(height)
                .bind(failed)
                .fetch_one(db)
                .await?
                {
                    return Ok::<(), sqlx::Error>(());
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await??;
        Ok(())
    }
    wait_for(&pool, "first", 105, false).await?;
    assert!(
        operation(
            &pool,
            "owner",
            "update_indexer",
            &json!({"rpc":"next","expectedRevision":1})
        )
        .await
        .is_err()
    );
    operation(
        &pool,
        "owner",
        "update_indexer",
        &json!({"rpc":"next","expectedRevision":2}),
    )
    .await?;
    // A node can go offline between the administrator's check and the runtime handover.
    second.store(u8::MAX, Ordering::Relaxed);
    wait_for(&pool, "first", 105, true).await?;
    second.store(3, Ordering::Relaxed);
    wait_for(&pool, "next", 106, false).await?;
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM blocks WHERE slot BETWEEN 100 AND 106")
            .fetch_one(&pool)
            .await?;
    assert_eq!(count, 7);
    let status = operation(&pool, "owner", "get_settings", &json!({})).await?;
    assert_eq!(status["runtime"]["services"][0]["revision"], 3);
    assert!(!status.to_string().contains(&urls[1]));
    servers.shutdown().await;
    Ok(())
}

#[tokio::test]
async fn prysm_finality_by_slot_rejects_a_changed_head() -> Result<()> {
    let version = Arc::new(AtomicU8::new(0));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let node = Node {
        http: Client::new(),
        url: format!("http://{}", listener.local_addr()?),
    };
    let pinned = Header {
        slot: 105,
        proposer: 0,
        root: root(105),
        parent: root(103),
        state: root(1105),
    };
    let app = Router::new()
        .route(
            "/eth/v1/beacon/states/{state}/finality_checkpoints",
            axum::routing::get(
                |axum::extract::Path(state): axum::extract::Path<String>| async move {
                    if state == "105" {
                        Json(json!({"data":{"finalized":{"epoch":"25"}}})).into_response()
                    } else {
                        StatusCode::NOT_FOUND.into_response()
                    }
                },
            ),
        )
        .fallback(mock_node)
        .with_state(version.clone());
    let server = tokio::spawn(async { axum::serve(listener, app).await.unwrap() });
    assert_eq!(finalized_epoch(&node, &pinned).await?, 25);
    version.store(1, Ordering::Relaxed);
    assert!(finalized_epoch(&node, &pinned).await.is_err());
    server.abort();
    Ok(())
}
