mod contents;
mod deposit_events;
mod participation;
mod registry;
mod runtime;
pub(crate) use runtime::{probe_endpoint, run};

use participation::collect_participation;

use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, StatusCode};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Clone)]
struct Node {
    http: Client,
    url: String,
}

impl Node {
    async fn optional(&self, path: &str) -> Result<Option<Value>> {
        let res = self
            .http
            .get(format!("{}{path}", self.url))
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| e.without_url())
            .with_context(|| format!("GET {path}"))?;
        if res.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let mut response: Value = res
            .error_for_status()
            .map_err(|e| e.without_url())
            .with_context(|| format!("GET {path}"))?
            .json()
            .await
            .map_err(|e| e.without_url())?;
        let data = response
            .get_mut("data")
            .context("missing data in Beacon API response")?;
        Ok(Some(data.take()))
    }

    async fn get(&self, path: &str) -> Result<Value> {
        self.optional(path)
            .await?
            .with_context(|| format!("missing Beacon data at {path}"))
    }

    async fn header(&self, id: &str) -> Result<Header> {
        Header::parse(&self.get(&format!("/eth/v1/beacon/headers/{id}")).await?)
    }
}

fn number(v: &Value) -> Result<i64> {
    let n = match v.as_str() {
        Some(s) => s.parse()?,
        None => v.as_i64().context("invalid integer")?,
    };
    ensure!(n >= 0, "negative consensus value");
    Ok(n)
}

fn hex(v: &Value, bytes: usize) -> Result<String> {
    let s = v.as_str().context("missing hexadecimal field")?;
    ensure!(
        s.len() == 2 + bytes * 2
            && s.starts_with("0x")
            && s.as_bytes()[2..].iter().all(u8::is_ascii_hexdigit),
        "invalid hexadecimal field"
    );
    Ok(s.to_ascii_lowercase())
}

pub(crate) struct Spec {
    pub(crate) genesis_root: String,
    genesis_time: i64,
    epoch_size: i64,
    slot_seconds: i64,
}

impl Spec {
    async fn load(node: &Node) -> Result<Self> {
        let (genesis, config) = tokio::try_join!(
            node.get("/eth/v1/beacon/genesis"),
            node.get("/eth/v1/config/spec")
        )?;
        let epoch_size = number(&config["SLOTS_PER_EPOCH"])?;
        let slot_seconds = number(&config["SECONDS_PER_SLOT"])?;
        ensure!(
            epoch_size > 0 && slot_seconds > 0,
            "invalid chain slot timing"
        );
        Ok(Self {
            genesis_root: hex(&genesis["genesis_validators_root"], 32)?,
            genesis_time: number(&genesis["genesis_time"])?,
            epoch_size,
            slot_seconds,
        })
    }
}

struct Header {
    slot: i64,
    proposer: i64,
    root: String,
    parent: String,
    state: String,
}

impl Header {
    fn parse(v: &Value) -> Result<Self> {
        ensure!(v["canonical"] == true, "header is no longer canonical");
        let h = &v["header"]["message"];
        Ok(Self {
            slot: number(&h["slot"])?,
            proposer: number(&h["proposer_index"])?,
            root: hex(&v["root"], 32)?,
            parent: hex(&h["parent_root"], 32)?,
            state: hex(&h["state_root"], 32)?,
        })
    }
}

struct Block {
    header: Header,
    contents: contents::Contents,
    deposits: Vec<deposit_events::Event>,
    attestations: i64,
    execution_number: Option<i64>,
    execution_hash: Option<String>,
    transactions: Option<i64>,
}

impl Block {
    async fn fetch(node: &Node, header: Header) -> Result<Self> {
        let data = node
            .get(&format!("/eth/v2/beacon/blocks/{}", header.root))
            .await?;
        let msg = &data["message"];
        ensure!(
            number(&msg["slot"])? == header.slot
                && hex(&msg["state_root"], 32)? == header.state
                && hex(&msg["parent_root"], 32)? == header.parent
                && number(&msg["proposer_index"])? == header.proposer,
            "block body does not match its header"
        );
        let body = &msg["body"];
        let attestations = body["attestations"]
            .as_array()
            .context("missing block attestations")?
            .len() as i64;
        let (execution_number, execution_hash, transactions) = match body.get("execution_payload") {
            Some(payload) => (
                Some(number(&payload["block_number"])?),
                Some(hex(&payload["block_hash"], 32)?),
                Some(
                    payload["transactions"]
                        .as_array()
                        .context("missing execution transactions")?
                        .len() as i64,
                ),
            ),
            None => (None, None, None),
        };
        let deposits = deposit_events::parse(body)?;
        Ok(Self {
            header,
            contents: contents::Contents::parse(&data, deposits.len()),
            deposits,
            attestations,
            execution_number,
            execution_hash,
            transactions,
        })
    }
}

// Choose a canonical block near the end of this batch. Empty or unavailable numbered slots
// alone never justify a skipped row. Only a child-to-parent link proves a gap.
async fn batch_tip(node: &Node, head: Header, desired: i64) -> Result<Header> {
    let mut probe = desired;
    let mut stride = 1i64;
    while probe < head.slot {
        if let Some(data) = node
            .optional(&format!("/eth/v1/beacon/headers/{probe}"))
            .await?
        {
            let header = Header::parse(&data)?;
            ensure!(header.slot == probe, "unexpected slot for numeric header");
            return Ok(header);
        }
        probe = probe.saturating_add(stride);
        stride = stride.saturating_mul(2);
    }
    Ok(head)
}

async fn finalized_epoch(node: &Node, head: &Header) -> Result<i64> {
    let path = |state: &str| format!("/eth/v1/beacon/states/{state}/finality_checkpoints");
    let checkpoints = match node.optional(&path(&head.state)).await? {
        Some(data) => data,
        None => {
            // Older Prysm nodes cannot look up the latest post-state by root until a
            // following block arrives. A numeric slot works as long as its root is unchanged.
            let slot = head.slot.to_string();
            let data = node.get(&path(&slot)).await?;
            let canonical = node.header(&slot).await?;
            ensure!(
                canonical.slot == head.slot && canonical.root == head.root,
                "head changed during finality lookup"
            );
            data
        }
    };
    number(&checkpoints["finalized"]["epoch"])
}

async fn index_batch(pool: &PgPool, node: &Node, spec: &Spec, backfill: i64) -> Result<bool> {
    let mut tx = pool.begin().await?;
    if !sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_xact_lock(70631401)")
        .fetch_one(&mut *tx)
        .await?
    {
        return Ok(false);
    }
    let head = node.header("head").await?;
    let floor = (head.slot - backfill + 1).max(0);
    sqlx::query("INSERT INTO indexer_state (id,genesis_root,first_slot) VALUES(1,$1,$2) ON CONFLICT DO NOTHING")
        .bind(&spec.genesis_root).bind(floor).execute(&mut *tx).await?;
    let (identity, first): (String, i64) =
        sqlx::query_as("SELECT genesis_root,first_slot FROM indexer_state WHERE id=1")
            .fetch_one(&mut *tx)
            .await?;
    ensure!(
        identity == spec.genesis_root,
        "configured node genesis differs from this database"
    );
    let last: Option<i64> = sqlx::query_scalar("SELECT max(slot) FROM blocks")
        .fetch_one(&mut *tx)
        .await?;
    let head_slot = head.slot;
    if last.is_some_and(|s| s > head_slot) {
        bail!("node head is behind the saved chain");
    }
    let finalized = finalized_epoch(node, &head).await?;
    ensure!(
        finalized <= head_slot / spec.epoch_size,
        "checkpoint is after head"
    );
    let previous_finalized: Option<i64> =
        sqlx::query_scalar("SELECT finalized_epoch FROM chain_state WHERE id=1")
            .fetch_one(&mut *tx)
            .await?;
    ensure!(
        previous_finalized.is_none_or(|prev| finalized >= prev),
        "node finality regressed"
    );

    let desired = (last.unwrap_or(first - 1) + 16).min(head_slot);
    let mut tip = batch_tip(node, head, desired).await?;
    let target = tip.slot;
    let mut delta = Vec::new();
    let first_changed = loop {
        if tip.slot < first {
            break first;
        }
        let existing: Option<Option<String>> =
            sqlx::query_scalar("SELECT block_root FROM blocks WHERE slot=$1")
                .bind(tip.slot)
                .fetch_optional(&mut *tx)
                .await?;
        if existing
            .as_ref()
            .is_some_and(|e| e.as_ref() == Some(&tip.root))
        {
            break tip.slot + 1;
        }
        if existing.is_some() && previous_finalized.is_some_and(|e| tip.slot <= e * spec.epoch_size)
        {
            bail!(
                "node conflicts with a stored finalized block at slot {}",
                tip.slot
            );
        }
        let parent = tip.parent.clone();
        let slot = tip.slot;
        delta.push(Block::fetch(node, tip).await?);
        if slot == first || slot == 0 {
            break first;
        }
        // When the stored parent is present, its child proves every intervening slot was skipped.
        let shared: Option<i64> = sqlx::query_scalar("SELECT slot FROM blocks WHERE block_root=$1")
            .bind(&parent)
            .fetch_optional(&mut *tx)
            .await?;
        if let Some(s) = shared {
            ensure!(s < slot, "parent slot is not before child");
            break (s + 1).max(first);
        }
        tip = node.header(&parent).await?;
        ensure!(
            tip.root == parent && tip.slot < slot,
            "broken beacon parent link"
        );
    };
    if first_changed <= target {
        if let Some(checkpoint) = previous_finalized {
            let conflict: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM blocks WHERE status='proposed' AND slot BETWEEN $1 AND $2)")
                .bind(first_changed).bind(checkpoint * spec.epoch_size).fetch_one(&mut *tx).await?;
            ensure!(!conflict, "attempted to replace finalized history");
        }
        store_delta(&mut tx, spec, first_changed, target, delta).await?;
    }
    sqlx::query("UPDATE chain_state SET current_slot=$1,finalized_epoch=$2,slots_per_epoch=$3,seconds_per_slot=$4,genesis_time=$5,updated_at=now() WHERE id=1 AND mode='live'")
        .bind(target).bind(finalized.min(target / spec.epoch_size)).bind(spec.epoch_size).bind(spec.slot_seconds).bind(spec.genesis_time).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(target < head_slot)
}

async fn store_delta(
    conn: &mut PgConnection,
    spec: &Spec,
    start: i64,
    end: i64,
    blocks: Vec<Block>,
) -> Result<()> {
    sqlx::query("WITH removed AS (DELETE FROM blocks WHERE slot BETWEEN $1 AND $2 RETURNING *)
        INSERT INTO forked_blocks SELECT * FROM removed WHERE block_root IS NOT NULL ON CONFLICT DO NOTHING")
        .bind(start).bind(end).execute(&mut *conn).await?;
    sqlx::query("INSERT INTO epochs(epoch,start_slot,end_slot,timestamp)
        SELECT e,e*$3,(e+1)*$3-1,$4+e*$3*$5 FROM generate_series($1::bigint,$2::bigint) AS e ON CONFLICT DO NOTHING")
        .bind(start / spec.epoch_size).bind(end / spec.epoch_size).bind(spec.epoch_size).bind(spec.genesis_time).bind(spec.slot_seconds)
        .execute(&mut *conn).await?;
    sqlx::query(
        "INSERT INTO blocks(slot,epoch,status,timestamp)
        SELECT s,s/$3,'skipped',$4+s*$5 FROM generate_series($1::bigint,$2::bigint) AS s",
    )
    .bind(start)
    .bind(end)
    .bind(spec.epoch_size)
    .bind(spec.genesis_time)
    .bind(spec.slot_seconds)
    .execute(&mut *conn)
    .await?;
    for b in blocks {
        let h = b.header;
        sqlx::query("UPDATE blocks SET status='proposed',proposer_index=$2,block_root=$3,parent_root=$4,state_root=$5,
            attestations=$6,execution_block_number=$7,execution_block_hash=$8,transactions=$9 WHERE slot=$1")
            .bind(h.slot).bind(h.proposer).bind(&h.root).bind(h.parent).bind(h.state).bind(b.attestations)
            .bind(b.execution_number).bind(b.execution_hash).bind(b.transactions).execute(&mut *conn).await?;
        deposit_events::insert(conn, h.slot, &b.deposits).await?;
        b.contents.save(conn, &h.root).await?;
        sqlx::query("DELETE FROM forked_blocks WHERE block_root=$1")
            .bind(h.root)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

async fn run_source(pool: PgPool, node: Node, spec: Spec, backfill: i64) {
    // Dropping a source also cancels each collector and rolls back its uncommitted work.
    let mut collectors = tokio::task::JoinSet::new();
    // Launch secondary collectors only after confirming the endpoint matches the persisted chain.
    let mut workers = false;
    loop {
        let wait = match index_batch(&pool, &node, &spec, backfill).await {
            Ok(behind) => {
                if !workers {
                    let db = pool.clone();
                    let source = node.clone();
                    let identity: Option<String> =
                        sqlx::query_scalar("SELECT genesis_root FROM indexer_state WHERE id=1")
                            .fetch_optional(&pool)
                            .await
                            .ok()
                            .flatten();
                    if identity.as_ref() == Some(&spec.genesis_root) {
                        collectors.spawn(deposit_events::backfill(pool.clone(), node.clone()));
                        collectors.spawn(registry::run(
                            pool.clone(),
                            node.clone(),
                            spec.slot_seconds,
                        ));
                        collectors.spawn(async move {
                            loop {
                                let seconds = match collect_participation(&db, &source).await {
                                    Ok(true) => 3,
                                    Ok(false) => 120,
                                    Err(e) => {
                                        eprintln!("Beacon participation: {e:#}");
                                        120
                                    }
                                };
                                sleep(Duration::from_secs(seconds)).await;
                            }
                        });
                        workers = true;
                    }
                }
                if behind {
                    0
                } else {
                    (spec.slot_seconds as u64 / 2).clamp(1, 12)
                }
            }
            Err(e) => {
                eprintln!("Beacon slot indexing: {e:#}");
                10
            }
        };
        sleep(Duration::from_secs(wait)).await;
    }
}

#[cfg(test)]
mod tests;
