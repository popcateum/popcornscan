use crate::api::Api;
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

#[derive(FromRow, Serialize)]
pub(crate) struct Sample {
    timestamp: DateTime<Utc>,
    rate: Option<f64>,
    voted: Option<f64>,
    eligible: Option<f64>,
}

// Preserve individual epochs on young chains. Older histories are sampled by
// time bucket using the latest completed measurement, like the daily reference chart.
pub(crate) async fn history(State(db): State<PgPool>) -> Api<Vec<Sample>> {
    let rows = sqlx::query_as("WITH span AS (
        SELECT greatest(1,ceil((max(timestamp)-min(timestamp))::numeric / 1500)::bigint) AS width
        FROM epochs WHERE participation_rate IS NOT NULL
    ), samples AS (
        SELECT DISTINCT ON (timestamp / width) timestamp,participation_rate,voted_gwei,eligible_gwei
        FROM epochs CROSS JOIN span WHERE participation_rate IS NOT NULL
        ORDER BY timestamp / width, timestamp DESC
    ) SELECT to_timestamp(timestamp) AS timestamp, participation_rate AS rate,
        voted_gwei::float8/1e9 AS voted, eligible_gwei::float8/1e9 AS eligible FROM samples ORDER BY samples.timestamp")
        .fetch_all(&db).await?;
    Ok(Json(rows))
}
