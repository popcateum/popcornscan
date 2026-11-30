use crate::models::*;
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/overview", get(overview))
        .route("/api/statistics", get(crate::statistics::history))
        .route("/api/scheduled", get(crate::scheduled::handler))
        .route("/api/deposits", get(crate::deposits::list))
        .route("/api/blocks", get(blocks))
        .route("/api/blocks/{id}", get(block))
        .route("/api/epochs", get(epochs))
        .route("/api/epochs/{id}", get(epoch))
        .route("/api/validators", get(validators))
        .route("/api/validators/{id}", get(validator))
        .route("/api/search", get(search))
        .with_state(pool)
}

pub(crate) struct Error(pub(crate) StatusCode, pub(crate) &'static str);
pub(crate) type Api<T> = Result<Json<T>, Error>;

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error": self.1}))).into_response()
    }
}

impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        eprintln!("PostgreSQL request failed: {err}");
        Self(
            StatusCode::SERVICE_UNAVAILABLE,
            "The explorer database is unavailable.",
        )
    }
}

impl From<QueryRejection> for Error {
    fn from(_: QueryRejection) -> Self {
        Self(StatusCode::BAD_REQUEST, "Invalid query parameters.")
    }
}

fn not_found<T>(value: Option<T>) -> Api<T> {
    value
        .map(Json)
        .ok_or(Error(StatusCode::NOT_FOUND, "No indexed record found."))
}

async fn health(State(db): State<PgPool>) -> Api<Health> {
    Ok(Json(sqlx::query_as(
        "SELECT 'ok'::text AS status, network, mode, current_slot, current_slot / slots_per_epoch AS current_epoch,
         (SELECT min(slot) FROM blocks) AS first_slot, genesis_time, updated_at, seconds_per_slot, slots_per_epoch,
         finalized_epoch * slots_per_epoch AS finalized_slot
         FROM chain_state WHERE id=1"
    ).fetch_one(&db).await?))
}

async fn snapshot(db: &PgPool) -> Result<Transaction<'static, Postgres>, Error> {
    let mut tx = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

async fn overview(State(db): State<PgPool>) -> Api<Overview> {
    let mut tx = snapshot(&db).await?;
    let state = sqlx::query_as(
        "SELECT network, mode, current_slot / slots_per_epoch AS current_epoch, finalized_epoch,
                current_slot, finalized_epoch * slots_per_epoch AS finalized_slot,
                active_validators, pending_validators, validator_snapshot_slot, slots_per_epoch,
                seconds_per_slot, updated_at FROM chain_state WHERE id=1",
    )
    .fetch_one(&mut *tx)
    .await?;
    let stake: Option<(f64, f64, i64)> = sqlx::query_as(
        "SELECT voted_gwei::float8 / 1e9::float8, eligible_gwei::float8 / 1e9::float8, epoch
         FROM epochs CROSS JOIN chain_state
         WHERE voted_gwei IS NOT NULL AND eligible_gwei IS NOT NULL
           AND timestamp BETWEEN genesis_time + current_slot * seconds_per_slot - 86400
                             AND genesis_time + current_slot * seconds_per_slot
         ORDER BY epoch DESC LIMIT 1",
    )
    .fetch_optional(&mut *tx)
    .await?;
    let participation = sqlx::query_as(
        "SELECT epoch, to_timestamp(timestamp) AS timestamp, participation_rate AS rate
         FROM epochs CROSS JOIN chain_state WHERE participation_rate IS NOT NULL
           AND timestamp BETWEEN genesis_time + current_slot * seconds_per_slot - 86400
                             AND genesis_time + current_slot * seconds_per_slot
         ORDER BY epoch",
    )
    .fetch_all(&mut *tx)
    .await?;
    let latest_blocks = sqlx::query_as(
        "SELECT * FROM explorer_blocks WHERE status<>'forked' ORDER BY slot DESC LIMIT 10",
    )
    .fetch_all(&mut *tx)
    .await?;
    let leaderboard = sqlx::query_as(
        "SELECT * FROM validator_details ORDER BY balance_gwei DESC, index LIMIT 10",
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(Overview {
        state,
        voted_ether: stake.map(|s| s.0),
        eligible_ether: stake.map(|s| s.1),
        participation_epoch: stake.map(|s| s.2),
        participation,
        latest_blocks,
        leaderboard,
    }))
}

#[derive(Default, Deserialize)]
struct ListParams {
    page: Option<i64>,
    limit: Option<i64>,
    status: Option<String>,
    epoch: Option<i64>,
    proposer: Option<i64>,
    sort: Option<String>,
    order: Option<String>,
    q: Option<String>,
    counts: Option<u8>,
}

pub(crate) struct Pagination {
    pub(crate) page: i64,
    pub(crate) limit: i64,
    pub(crate) offset: i64,
}

pub(crate) fn direction(input: Option<&str>, default: &'static str) -> Result<&'static str, Error> {
    match input {
        None => Ok(default),
        Some("asc") => Ok("ASC"),
        Some("desc") => Ok("DESC"),
        _ => Err(Error(StatusCode::BAD_REQUEST, "Unknown sort direction.")),
    }
}

impl ListParams {
    fn pagination(&self) -> Result<Pagination, Error> {
        Pagination::new(self.page, self.limit)
    }
}

impl Pagination {
    pub(crate) fn new(page: Option<i64>, limit: Option<i64>) -> Result<Self, Error> {
        let page = page.unwrap_or(1);
        let limit = limit.unwrap_or(25);
        if page < 1 || !(1..=100).contains(&limit) {
            return Err(Error(
                StatusCode::BAD_REQUEST,
                "Page must be positive and limit must be between 1 and 100.",
            ));
        }
        let offset = (page - 1).checked_mul(limit).ok_or(Error(
            StatusCode::BAD_REQUEST,
            "Page exceeds supported range.",
        ))?;
        Ok(Pagination {
            page,
            limit,
            offset,
        })
    }

    pub(crate) fn result<T>(&self, items: Vec<T>, total: i64) -> Json<Page<T>> {
        Json(Page {
            page: self.page,
            limit: self.limit,
            items,
            total,
        })
    }
}

async fn blocks(
    State(db): State<PgPool>,
    params: Result<Query<ListParams>, QueryRejection>,
) -> Api<Page<Block>> {
    let Query(q) = params?;
    let pager = q.pagination()?;
    let status = match q.status.as_deref() {
        Some(s @ ("forked" | "proposed" | "skipped")) => Some(s),
        None | Some("all" | "") => None,
        _ => return Err(Error(StatusCode::BAD_REQUEST, "Unknown block status.")),
    };
    let term = q.q.as_deref().unwrap_or("").trim().to_lowercase();
    let filters = "FROM explorer_blocks WHERE
        (CASE WHEN $1::text IS NULL THEN status<>'forked' ELSE status=$1 END)
        AND ($2::bigint IS NULL OR epoch=$2) AND ($3::bigint IS NULL OR proposer_index=$3)
        AND ($4='' OR slot=$5 OR strpos(lower(graffiti_text),$4)>0)";
    let order = direction(q.order.as_deref(), "DESC")?;
    let rows_sql =
        format!("SELECT * {filters} ORDER BY slot {order}, block_root LIMIT $6 OFFSET $7");
    let total_sql = format!("SELECT count(*) {filters}");
    let mut tx = snapshot(&db).await?;
    let items = sqlx::query_as(&rows_sql)
        .bind(status)
        .bind(q.epoch)
        .bind(q.proposer)
        .bind(&term)
        .bind(numeric_id(&term))
        .bind(pager.limit)
        .bind(pager.offset)
        .fetch_all(&mut *tx)
        .await?;
    let total = sqlx::query_scalar(&total_sql)
        .bind(status)
        .bind(q.epoch)
        .bind(q.proposer)
        .bind(&term)
        .bind(numeric_id(&term))
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(pager.result(items, total))
}

fn numeric_id(s: &str) -> Option<i64> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

fn hex_id(s: &str, digits: usize) -> bool {
    s.len() == digits + 2
        && s.starts_with("0x")
        && s.as_bytes()[2..].iter().all(u8::is_ascii_hexdigit)
}

async fn block(State(db): State<PgPool>, Path(id): Path<String>) -> Api<BlockDetail> {
    let id = id.to_ascii_lowercase();
    let slot = numeric_id(&id);
    if slot.is_none() && !hex_id(&id, 64) {
        return not_found(None);
    }
    not_found(
        sqlx::query_as(
            "SELECT b.*, coalesce(c.fields, '{}'::jsonb) - 'graffiti' - 'deposits' AS extra
        FROM explorer_blocks b LEFT JOIN block_contents c USING(block_root)
        WHERE (b.slot=$1 AND b.status<>'forked') OR b.block_root=$2 LIMIT 1",
        )
        .bind(slot)
        .bind(id)
        .fetch_optional(&db)
        .await?,
    )
}

async fn epochs(
    State(db): State<PgPool>,
    params: Result<Query<ListParams>, QueryRejection>,
) -> Api<Page<Epoch>> {
    let Query(q) = params?;
    let pager = q.pagination()?;
    let term = q.q.as_deref().unwrap_or("").trim();
    let mut tx = snapshot(&db).await?;
    let items =
        sqlx::query_as(&format!("SELECT * FROM explorer_epochs WHERE $3='' OR epoch=$4 ORDER BY epoch {} LIMIT $1 OFFSET $2",direction(q.order.as_deref(),"DESC")?))
            .bind(pager.limit)
            .bind(pager.offset).bind(term).bind(numeric_id(term))
            .fetch_all(&mut *tx)
            .await?;
    let total = sqlx::query_scalar("SELECT count(*) FROM epochs WHERE $1='' OR epoch=$2")
        .bind(term)
        .bind(numeric_id(term))
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(pager.result(items, total))
}

async fn epoch(State(db): State<PgPool>, Path(id): Path<String>) -> Api<Epoch> {
    not_found(
        sqlx::query_as("SELECT * FROM explorer_epochs WHERE epoch=$1")
            .bind(numeric_id(&id))
            .fetch_optional(&db)
            .await?,
    )
}

async fn validators(
    State(db): State<PgPool>,
    params: Result<Query<ListParams>, QueryRejection>,
) -> Api<ValidatorPage> {
    let Query(q) = params?;
    let pager = q.pagination()?;
    let status = q.status.as_deref().unwrap_or("all");
    let pattern = match status {
        "" | "all" | "slashed" => None,
        "active" | "pending" | "exited" | "withdrawal" => Some(format!("{status}\\_%")),
        "active_ongoing"
        | "active_exiting"
        | "active_slashed"
        | "pending_queued"
        | "pending_initialized"
        | "exited_unslashed"
        | "exited_slashed"
        | "withdrawal_possible"
        | "withdrawal_done" => Some(status.replace('_', "\\_")),
        _ => return Err(Error(StatusCode::BAD_REQUEST, "Unknown validator status.")),
    };
    let order = match q.sort.as_deref() {
        None | Some("" | "index") => format!("index {}", direction(q.order.as_deref(), "ASC")?),
        Some("balance") => format!(
            "balance_gwei {}, index",
            direction(q.order.as_deref(), "DESC")?
        ),
        _ => {
            return Err(Error(
                StatusCode::BAD_REQUEST,
                "Unknown validator sort order.",
            ));
        }
    };
    let term = q.q.as_deref().unwrap_or("").trim().to_lowercase();
    let filters = "FROM validator_details WHERE ($1::text IS NULL OR status LIKE $1) AND (NOT $2::bool OR slashed)
        AND ($3='' OR index=$4 OR starts_with(pubkey,$3))";
    let rows_sql = format!("SELECT * {filters} ORDER BY {order} LIMIT $5 OFFSET $6");
    let total_sql = format!("SELECT count(*) {filters}");
    let slashed = status == "slashed";
    let mut tx = snapshot(&db).await?;
    let items = sqlx::query_as(&rows_sql)
        .bind(&pattern)
        .bind(slashed)
        .bind(&term)
        .bind(numeric_id(&term))
        .bind(pager.limit)
        .bind(pager.offset)
        .fetch_all(&mut *tx)
        .await?;
    let total = sqlx::query_scalar(&total_sql)
        .bind(&pattern)
        .bind(slashed)
        .bind(&term)
        .bind(numeric_id(&term))
        .fetch_one(&mut *tx)
        .await?;
    let counts = if q.counts == Some(1) {
        sqlx::query_as(
            "SELECT count(*) AS total,
            count(*) FILTER (WHERE starts_with(status,'active_')) AS active,
            count(*) FILTER (WHERE starts_with(status,'pending_')) AS pending,
            count(*) FILTER (WHERE starts_with(status,'exited_')) AS exited,
            count(*) FILTER (WHERE slashed) AS slashed FROM validators",
        )
        .fetch_optional(&mut *tx)
        .await?
    } else {
        None
    };
    tx.commit().await?;
    Ok(Json(ValidatorPage {
        page: pager.result(items, total).0,
        counts,
    }))
}

async fn validator(State(db): State<PgPool>, Path(id): Path<String>) -> Api<ValidatorDetail> {
    let id = id.to_ascii_lowercase();
    let index = numeric_id(&id);
    if index.is_none() && !hex_id(&id, 96) {
        return not_found(None);
    }
    not_found(
        sqlx::query_as(
            "SELECT v.*, (SELECT coalesce(sum(amount_gwei),0)::float8/1e9
        FROM deposits d WHERE d.pubkey=v.pubkey) AS deposits_amount FROM validator_details v
        WHERE v.index=$1 OR v.pubkey=$2",
        )
        .bind(index)
        .bind(id)
        .fetch_optional(&db)
        .await?,
    )
}

#[derive(Deserialize)]
struct Search {
    #[serde(default)]
    q: String,
}

async fn search(
    State(db): State<PgPool>,
    params: Result<Query<Search>, QueryRejection>,
) -> Api<SearchResults> {
    let Query(params) = params?;
    let q = params.q.trim().to_ascii_lowercase();
    let results = if let Some(number) = numeric_id(&q) {
        sqlx::query_as(
            "SELECT 'epoch'::text AS kind, epoch AS id, 'Epoch ' || epoch AS label, NULL::text AS root FROM epochs WHERE epoch=$1
             UNION ALL SELECT 'block', slot, 'Slot ' || slot, NULL FROM blocks WHERE slot=$1
             UNION ALL SELECT 'validator', validator_index, 'Validator ' || validator_index, NULL FROM validators WHERE validator_index=$1"
        ).bind(number).fetch_all(&db).await?
    } else if hex_id(&q, 64) {
        sqlx::query_as(
            "SELECT 'block'::text AS kind, slot AS id, 'Slot ' || slot AS label, block_root AS root FROM blocks WHERE block_root=$1
             UNION ALL SELECT 'block', slot, 'Forked block at slot ' || slot, block_root FROM forked_blocks WHERE block_root=$1
               AND NOT EXISTS (SELECT 1 FROM blocks WHERE block_root=$1)"
        ).bind(q).fetch_all(&db).await?
    } else if hex_id(&q, 96) {
        sqlx::query_as(
            "SELECT 'validator'::text AS kind, validator_index AS id, 'Validator ' || validator_index AS label, NULL::text AS root
             FROM validators WHERE pubkey=$1"
        ).bind(q).fetch_all(&db).await?
    } else {
        Vec::new()
    };
    Ok(Json(SearchResults { results }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_ids_and_pagination_boundaries() {
        assert_eq!(numeric_id("000"), Some(0));
        assert_eq!(numeric_id("-1"), None);
        assert_eq!(numeric_id("18446744073709551615"), None);
        assert!(!hex_id(&format!("0x{}!", "a".repeat(63)), 64));
        assert!(hex_id(&format!("0x{}", "a".repeat(96)), 96));
        assert!(
            ListParams {
                page: Some(i64::MAX),
                limit: Some(10),
                ..Default::default()
            }
            .pagination()
            .is_err()
        );
        assert!(
            ListParams {
                limit: Some(101),
                ..Default::default()
            }
            .pagination()
            .is_err()
        );
    }
}
