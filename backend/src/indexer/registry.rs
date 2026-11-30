use super::{Node, hex, number};
use anyhow::{Context, Result, ensure};
use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use sqlx::{PgPool, Postgres, QueryBuilder};
use std::{fmt, io::BufReader, time::Duration};
use tokio::{sync::mpsc, time::sleep};

const BATCH_SIZE: usize = 500;
const SNAPSHOT_SECONDS: i64 = 60 * 60;

struct Validator {
    index: i64,
    pubkey: String,
    status: String,
    balance: i64,
    effective_balance: i64,
    activation_epoch: Option<i64>,
    eligibility: Option<i64>,
    exit_epoch: Option<i64>,
    withdrawal: String,
    slashed: bool,
}

fn epoch(value: &Value) -> Result<Option<i64>> {
    if value.as_str() == Some("18446744073709551615") {
        return Ok(None);
    }
    number(value).map(Some)
}

impl Validator {
    fn parse(row: Value) -> Result<Self> {
        let v = &row["validator"];
        Ok(Self {
            index: number(&row["index"])?,
            status: row["status"]
                .as_str()
                .context("missing validator status")?
                .to_owned(),
            balance: number(&row["balance"])?,
            pubkey: hex(&v["pubkey"], 48)?,
            effective_balance: number(&v["effective_balance"])?,
            activation_epoch: epoch(&v["activation_epoch"])?,
            eligibility: v
                .get("activation_eligibility_epoch")
                .map(epoch)
                .transpose()?
                .flatten(),
            exit_epoch: epoch(&v["exit_epoch"])?,
            withdrawal: hex(&v["withdrawal_credentials"], 32)?,
            slashed: v["slashed"].as_bool().context("missing slashed flag")?,
        })
    }
}

// Decode one array element at a time and apply backpressure while PostgreSQL is writing.
// A truncated JSON response fails the worker and rolls back the entire snapshot.
struct Pipeline<'a>(&'a mpsc::Sender<Vec<Validator>>);

impl<'de> Visitor<'de> for Pipeline<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("beacon validator response")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<(), M::Error> {
        let mut seen = false;
        while let Some(key) = map.next_key::<String>()? {
            if key == "data" {
                if seen {
                    return Err(de::Error::duplicate_field("data"));
                }
                map.next_value_seed(Pipeline(self.0))?;
                seen = true;
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        if !seen {
            return Err(de::Error::missing_field("data"));
        }
        Ok(())
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<(), S::Error> {
        let mut rows = Vec::with_capacity(BATCH_SIZE);
        while let Some(row) = seq.next_element::<Value>()? {
            rows.push(Validator::parse(row).map_err(de::Error::custom)?);
            if rows.len() == BATCH_SIZE {
                self.0.blocking_send(rows).map_err(de::Error::custom)?;
                rows = Vec::with_capacity(BATCH_SIZE);
            }
        }
        if !rows.is_empty() {
            self.0.blocking_send(rows).map_err(de::Error::custom)?;
        }
        Ok(())
    }
}

impl<'de> DeserializeSeed<'de> for Pipeline<'_> {
    type Value = ();
    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}

fn download(url: String, sender: mpsc::Sender<Vec<Validator>>) -> Result<()> {
    use serde::Deserializer;
    let response = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(1800))
        .build()?
        .get(url)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| e.without_url())?
        .error_for_status()
        .map_err(|e| e.without_url())?;
    let mut json =
        serde_json::Deserializer::from_reader(BufReader::with_capacity(128 * 1024, response));
    (&mut json).deserialize_map(Pipeline(&sender))?;
    json.end()?;
    Ok(())
}

pub(super) async fn snapshot(pool: &PgPool, node: &Node, seconds_per_slot: i64) -> Result<()> {
    let mut tx = pool.begin().await?;
    if !sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_xact_lock(70631402)")
        .fetch_one(&mut *tx)
        .await?
    {
        return Ok(());
    }
    let (previous, finalized, epoch_size): (Option<i64>, Option<i64>, i64) = sqlx::query_as(
        "SELECT validator_snapshot_slot,finalized_epoch,slots_per_epoch FROM chain_state WHERE id=1").fetch_one(&mut *tx).await?;
    let Some(checkpoint) = finalized else {
        return Ok(());
    };
    let snapshot_due = |slot: i64| {
        previous
            .is_none_or(|last| (slot - last).saturating_mul(seconds_per_slot) >= SNAPSHOT_SECONDS)
    };
    if !snapshot_due(checkpoint * epoch_size) {
        return Ok(());
    }
    let state = node.header("finalized").await?;
    if !snapshot_due(state.slot) {
        return Ok(());
    }
    let url = format!(
        "{}/eth/v1/beacon/states/{}/validators",
        node.url, state.state
    );
    let (sender, mut receiver) = mpsc::channel(2);
    let stream = tokio::task::spawn_blocking(move || download(url, sender));
    let (mut total, mut active, mut pending, mut max_index) = (0i64, 0i64, 0i64, -1i64);
    while let Some(batch) = receiver.recv().await {
        for row in &batch {
            total += 1;
            max_index = max_index.max(row.index);
            active += i64::from(row.status.starts_with("active_"));
            pending += i64::from(row.status.starts_with("pending_"));
        }
        let mut query: QueryBuilder<Postgres> = QueryBuilder::new("INSERT INTO validators
            (validator_index,pubkey,status,balance_gwei,effective_balance_gwei,activation_epoch,exit_epoch,withdrawal_credentials,slashed,activation_eligibility_epoch) ");
        query.push_values(&batch, |mut b, v| {
            b.push_bind(v.index)
                .push_bind(&v.pubkey)
                .push_bind(&v.status)
                .push_bind(v.balance)
                .push_bind(v.effective_balance)
                .push_bind(v.activation_epoch)
                .push_bind(v.exit_epoch)
                .push_bind(&v.withdrawal)
                .push_bind(v.slashed)
                .push_bind(v.eligibility);
        });
        query.push(" ON CONFLICT (validator_index) DO UPDATE SET status=EXCLUDED.status,balance_gwei=EXCLUDED.balance_gwei,
            effective_balance_gwei=EXCLUDED.effective_balance_gwei,activation_epoch=EXCLUDED.activation_epoch,
            exit_epoch=EXCLUDED.exit_epoch,withdrawal_credentials=EXCLUDED.withdrawal_credentials,slashed=EXCLUDED.slashed,activation_eligibility_epoch=EXCLUDED.activation_eligibility_epoch
            WHERE (validators.status,validators.balance_gwei,validators.effective_balance_gwei,validators.activation_epoch,
                   validators.exit_epoch,validators.withdrawal_credentials,validators.slashed,validators.activation_eligibility_epoch) IS DISTINCT FROM
                  (EXCLUDED.status,EXCLUDED.balance_gwei,EXCLUDED.effective_balance_gwei,EXCLUDED.activation_epoch,
                   EXCLUDED.exit_epoch,EXCLUDED.withdrawal_credentials,EXCLUDED.slashed,EXCLUDED.activation_eligibility_epoch)");
        query.build().execute(&mut *tx).await?;
    }
    stream.await??;
    ensure!(
        total > 0 && total == max_index + 1,
        "incomplete validator registry"
    );
    sqlx::query("UPDATE chain_state SET active_validators=$1,pending_validators=$2,validator_snapshot_slot=$3 WHERE id=1")
        .bind(active).bind(pending).bind(state.slot).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

pub(super) async fn run(pool: PgPool, node: Node, slot_seconds: i64) {
    loop {
        if let Err(e) = snapshot(&pool, &node, slot_seconds).await {
            eprintln!("Beacon registry snapshot: {e:#}");
        }
        sleep(Duration::from_secs(60)).await;
    }
}
