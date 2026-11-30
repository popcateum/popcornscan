use anyhow::{Context, Result, bail, ensure};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};

mod brand;
mod image;
mod network;
pub(crate) use image::static_webp;
pub(crate) use network::resolve;

pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/api/branding", get(public_brand))
        .route("/api/branding/assets/{digest}", get(asset))
}

async fn public_brand(State(db): State<PgPool>) -> crate::api::Api<Value> {
    Ok(Json(brand::current(&db).await?))
}

async fn asset(
    State(db): State<PgPool>,
    Path(digest): Path<String>,
) -> Result<Response, crate::api::Error> {
    let missing = || crate::api::Error(StatusCode::NOT_FOUND, "Unknown brand image.");
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(missing());
    }
    let bytes: Vec<u8> = sqlx::query_scalar("SELECT image FROM admin_brand_assets WHERE digest=$1")
        .bind(digest)
        .fetch_optional(&db)
        .await?
        .ok_or_else(missing)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/webp"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        bytes,
    )
        .into_response())
}

fn expected(args: &Value) -> Result<i64> {
    args["expectedRevision"]
        .as_i64()
        .filter(|n| *n > 0)
        .context("Reload the current settings before saving.")
}

fn fields(args: &Value, allowed: &[&str]) -> Result<()> {
    let obj = args
        .as_object()
        .context("Settings must be a JSON object.")?;
    ensure!(
        obj.keys().any(|k| allowed.contains(&k.as_str())),
        "Select a setting to change."
    );
    ensure!(
        obj.keys().all(|k| allowed.contains(&k.as_str())
            || matches!(
                k.as_str(),
                "expectedRevision" | "idempotency_key" | "reason"
            )),
        "Unknown setting."
    );
    Ok(())
}

pub async fn operation(pool: &PgPool, actor: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "get_settings" => {
            let chain_name: String =
                sqlx::query_scalar("SELECT network FROM chain_state WHERE id=1")
                    .fetch_one(pool)
                    .await?;
            let currency = std::env::var("CURRENCY_SYMBOL").unwrap_or_else(|_| "ETH".into());
            Ok(
                json!({"branding":brand::current(pool).await?, "brandHistory":brand::history(pool).await?,
                "defaults":{"chainName":chain_name,"currencySymbol":currency},
                "runtime":network::status(pool).await?, "rpcCandidates":network::aliases(pool).await?}),
            )
        }
        "get_indexer_status" => network::status(pool).await,
        "test_rpc" => {
            network::test(
                pool,
                args["rpc"].as_str().context("Choose a Beacon endpoint.")?,
            )
            .await
        }
        "register_rpc" | "update_indexer" | "publish_branding" | "restore_branding" => {
            let mut tx = pool.begin().await?;
            let result = if name == "register_rpc" {
                network::register(&mut tx, args).await?
            } else {
                apply(&mut tx, actor, name, args).await?
            };
            tx.commit().await?;
            Ok(result)
        }
        _ => bail!("Unknown settings operation."),
    }
}

pub async fn apply(
    tx: &mut Transaction<'_, Postgres>,
    actor: &str,
    name: &str,
    args: &Value,
) -> Result<Value> {
    match name {
        "update_indexer" => network::update(tx, args).await,
        "publish_branding" | "restore_branding" => {
            sqlx::query("SELECT pg_advisory_xact_lock(70631406)")
                .execute(&mut **tx)
                .await?;
            brand::publish(tx, actor, name, args).await
        }
        _ => bail!("Unknown settings change."),
    }
}
