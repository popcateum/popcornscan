use super::*;
use crate::admin_settings::resolve;
use tokio::task::JoinSet;

fn node_for(url: &str, timeout: u64) -> Result<Node> {
    Ok(Node {
        http: Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(timeout))
            .build()?,
        url: url.trim_end_matches('/').to_owned(),
    })
}

// Compare both the genesis identity and slot timing before a collector can use a replacement.
pub(crate) async fn probe_endpoint(
    db: &mut PgConnection,
    url: &str,
    is_default: bool,
) -> Result<(Spec, i64)> {
    let (mode, root, time, slots, seconds, indexed): (
        String,
        Option<String>,
        Option<i64>,
        i64,
        i64,
        Option<i64>,
    ) = sqlx::query_as(
        "SELECT mode,genesis_root,genesis_time,slots_per_epoch,seconds_per_slot,current_slot
            FROM chain_state LEFT JOIN indexer_state USING(id) WHERE id=1",
    )
    .fetch_one(&mut *db)
    .await?;
    ensure!(
        mode == "live",
        "RPC settings require a live beacon chain database."
    );
    let node = node_for(url, 6)?;
    let (spec, head) = tokio::try_join!(Spec::load(&node), node.header("head")).map_err(|_| {
        anyhow::anyhow!(
            "The endpoint did not return a valid Beacon genesis, configuration and head."
        )
    })?;
    if let Some(stored) = root {
        ensure!(
            stored == spec.genesis_root,
            "Beacon genesis differs from the indexed chain."
        );
    } else if !is_default {
        let trusted = node_for(&resolve(db, "default").await?, 6)?;
        let baseline = Spec::load(&trusted)
            .await
            .context("The initial Beacon endpoint must confirm the chain identity.")?;
        ensure!(
            baseline.genesis_root == spec.genesis_root
                && baseline.genesis_time == spec.genesis_time
                && baseline.epoch_size == spec.epoch_size
                && baseline.slot_seconds == spec.slot_seconds,
            "Beacon genesis or timing differs from the configured chain."
        );
    }
    if let Some(stored) = time {
        ensure!(
            stored == spec.genesis_time && slots == spec.epoch_size && seconds == spec.slot_seconds,
            "Beacon genesis time or slot schedule differs from the indexed chain."
        );
    }
    ensure!(
        indexed.is_none_or(|tip| tip <= head.slot),
        "The Beacon endpoint is behind the indexed chain."
    );
    Ok((spec, head.slot))
}

async fn switch(db: &PgPool, alias: &str, backfill: i64, active: &mut JoinSet<()>) -> Result<()> {
    let mut conn = db.acquire().await?;
    let url = resolve(&mut conn, alias).await?;
    let (spec, _) = probe_endpoint(&mut conn, &url, alias == "default").await?;
    let source = node_for(&url, 30)?;
    drop(conn);
    active.shutdown().await;
    active.spawn(run_source(db.clone(), source, spec, backfill));
    Ok(())
}

#[derive(Default)]
struct Collector {
    tasks: JoinSet<()>,
    revision: i64,
    rpc: Option<String>,
    last_applied: Option<(i64, String)>,
}

impl Collector {
    async fn activate(
        &mut self,
        db: &PgPool,
        revision: i64,
        rpc: String,
        backfill: i64,
    ) -> Result<()> {
        switch(db, &rpc, backfill, &mut self.tasks).await?;
        self.last_applied = Some((revision, rpc.clone()));
        self.rpc = Some(rpc);
        self.revision = revision;
        Ok(())
    }

    async fn poll(&mut self, db: &PgPool, backfill: i64) -> Result<()> {
        let (desired_revision, desired_rpc): (i64, String) =
            sqlx::query_as("SELECT revision,rpc FROM beacon_runtime WHERE id=1")
                .fetch_one(db)
                .await?;
        if self.tasks.try_join_next().is_some() {
            self.rpc = None;
            self.revision = 0;
        }
        let mut error = None;
        if (self.rpc.is_none() || desired_revision != self.revision)
            && let Err(e) = self
                .activate(db, desired_revision, desired_rpc.clone(), backfill)
                .await
        {
            eprintln!("Beacon endpoint validation: {e:#}");
            error = Some("Cannot verify the selected Beacon endpoint against the indexed chain.");
            // Keep a running source. On cold start try the previously applied source first.
            if self.rpc.is_none() {
                if self.last_applied.is_none() {
                    self.last_applied = sqlx::query_as(
                        "SELECT revision,rpc FROM beacon_runtime_status WHERE id=1 AND rpc IS NOT NULL"
                    ).fetch_optional(db).await?;
                }
                let (revision, fallback) = self
                    .last_applied
                    .clone()
                    .unwrap_or_else(|| (0, "default".into()));
                if fallback != desired_rpc {
                    let _ = self.activate(db, revision, fallback, backfill).await;
                }
            }
        }
        sqlx::query(
            "INSERT INTO beacon_runtime_status(id,revision,rpc,error,applied_at)
             VALUES(1,$1,$2,$3,CASE WHEN $2::text IS NOT NULL THEN now() END)
             ON CONFLICT(id) DO UPDATE SET error=EXCLUDED.error,seen_at=now(),
                revision=CASE WHEN EXCLUDED.rpc IS NULL THEN beacon_runtime_status.revision ELSE EXCLUDED.revision END,
                rpc=coalesce(EXCLUDED.rpc,beacon_runtime_status.rpc),
                applied_at=CASE WHEN EXCLUDED.rpc IS NOT NULL AND (beacon_runtime_status.revision<>EXCLUDED.revision OR
                    beacon_runtime_status.rpc IS DISTINCT FROM EXCLUDED.rpc) THEN EXCLUDED.applied_at ELSE beacon_runtime_status.applied_at END"
        )
        .bind(self.revision).bind(self.rpc.as_deref()).bind(error).execute(db).await?;
        Ok(())
    }
}

pub async fn run(pool: PgPool) {
    let backfill = match std::env::var("INDEXER_BACKFILL_SLOTS")
        .ok()
        .map(|v| v.parse::<i64>())
        .transpose()
    {
        Ok(v) if v.is_none_or(|n| n > 0) => v.unwrap_or(128),
        _ => {
            eprintln!("INDEXER_BACKFILL_SLOTS must be a positive integer");
            return;
        }
    };
    let mut collector = Collector::default();
    loop {
        if let Err(e) = collector.poll(&pool, backfill).await {
            eprintln!("Beacon indexer configuration: {e:#}");
        }
        sleep(Duration::from_secs(5)).await;
    }
}
