use crate::{
    api::{Api, Error, Pagination},
    models::Page,
};
use axum::{
    extract::{Query, State, rejection::QueryRejection},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};

#[derive(Deserialize)]
pub(crate) struct Params {
    page: Option<i64>,
    limit: Option<i64>,
    kind: Option<String>,
    slot: Option<i64>,
    pubkey: Option<String>,
    q: Option<String>,
    chart: Option<u8>,
    order: Option<String>,
}

#[derive(FromRow, Serialize)]
pub(crate) struct Deposit {
    slot: i64,
    epoch: i64,
    timestamp: DateTime<Utc>,
    position: i32,
    kind: String,
    pubkey: String,
    withdrawal_credentials: String,
    amount: f64,
    request_index: Option<i64>,
    validator_index: Option<i64>,
}

#[derive(Serialize, FromRow)]
pub(crate) struct DailyCount {
    date: String,
    count: i64,
}

#[derive(Serialize)]
pub(crate) struct DepositPage {
    #[serde(flatten)]
    page: Page<Deposit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<Vec<DailyCount>>,
}

pub(crate) async fn list(
    State(db): State<PgPool>,
    q: Result<Query<Params>, QueryRejection>,
) -> Api<DepositPage> {
    let Query(q) = q?;
    let page = Pagination::new(q.page, q.limit)?;
    let kind = match q.kind.as_deref() {
        None | Some("" | "all") => None,
        Some(k @ ("beacon" | "request")) => Some(k),
        _ => return Err(Error(StatusCode::BAD_REQUEST, "Unknown deposit type.")),
    };
    let mut tx = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let term = q.q.as_deref().unwrap_or("").trim();
    let numeric = term.parse::<i64>().ok();
    let pubkey = q.pubkey.map(|s| s.to_ascii_lowercase());
    let filters = "FROM deposits d JOIN blocks b USING(slot)
      WHERE ($1::text IS NULL OR d.kind=$1) AND ($2::bigint IS NULL OR d.slot=$2)
        AND ($3::text IS NULL OR d.pubkey=$3) AND ($4='' OR d.slot=$5 OR b.epoch=$5)";
    let total = sqlx::query_scalar(&format!("SELECT count(*) {filters}"))
        .bind(kind)
        .bind(q.slot)
        .bind(&pubkey)
        .bind(term)
        .bind(numeric)
        .fetch_one(&mut *tx)
        .await?;
    let order = crate::api::direction(q.order.as_deref(), "DESC")?;
    let sql = format!(
        "SELECT d.slot,b.epoch,to_timestamp(b.timestamp) AS timestamp,d.position,d.kind,d.pubkey,
        d.withdrawal_credentials,d.amount_gwei::float8/1e9 AS amount,d.request_index,
        (SELECT validator_index FROM validators v WHERE v.pubkey=d.pubkey) AS validator_index
        {filters} ORDER BY d.slot {order},d.kind,d.position LIMIT $6 OFFSET $7"
    );
    let items = sqlx::query_as(&sql)
        .bind(kind)
        .bind(q.slot)
        .bind(&pubkey)
        .bind(term)
        .bind(numeric)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(&mut *tx)
        .await?;
    let history = if q.chart == Some(1) {
        Some(sqlx::query_as("WITH bounds AS (
            SELECT (SELECT timestamp FROM blocks ORDER BY slot LIMIT 1)/86400 AS first_day,
                   (SELECT timestamp FROM blocks ORDER BY slot DESC LIMIT 1)/86400 AS last_day
        ), days AS (
            SELECT generate_series(greatest(first_day,last_day-29),last_day) AS day FROM bounds
        ), counts AS (
            SELECT b.timestamp/86400 AS day,count(*) AS n FROM deposits d JOIN blocks b USING(slot)
            WHERE ($1::text IS NULL OR d.kind=$1) AND b.timestamp/86400 >= (SELECT min(day) FROM days)
            GROUP BY b.timestamp/86400
        ) SELECT (date '1970-01-01'+day::int)::text AS date, coalesce(n,0) AS count
          FROM days LEFT JOIN counts USING(day) ORDER BY day")
          .bind(kind).fetch_all(&mut *tx).await?)
    } else {
        None
    };
    tx.commit().await?;
    Ok(axum::Json(DepositPage {
        page: page.result(items, total).0,
        history,
    }))
}

pub(crate) async fn seed(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO deposits(slot,kind,position,pubkey,withdrawal_credentials,amount_gwei,request_index)
        SELECT slot,CASE WHEN slot%2=0 THEN 'beacon' ELSE 'request' END,1,v.pubkey,v.withdrawal_credentials,
               CASE WHEN slot%5=0 THEN 1000000000::bigint ELSE 32000000000::bigint END,
               CASE WHEN slot%2=1 THEN 2000000+row_number() OVER(ORDER BY slot) END
        FROM blocks JOIN validators v ON v.validator_index=(slot*31)%1500
        WHERE blocks.status='proposed' AND slot%101=0 ON CONFLICT DO NOTHING").execute(conn).await?;
    Ok(())
}
