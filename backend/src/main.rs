mod admin;
mod admin_mcp;
mod admin_settings;
mod api;
mod deposits;
mod indexer;
mod models;
mod scheduled;
mod statistics;

use anyhow::{Context, Result, ensure};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::env;

async fn initialize(pool: &PgPool, mode: &str, network: &str) -> Result<()> {
    sqlx::migrate!().run(pool).await?;
    let mut tx = pool.begin().await?;
    // Serialize initial seeding with other instances sharing the same database.
    let inserted = sqlx::query(
        "INSERT INTO chain_state(id, mode, network) VALUES (1, $1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(mode)
    .bind(network)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    let existing: String = sqlx::query_scalar("SELECT mode FROM chain_state WHERE id = 1")
        .fetch_one(&mut *tx)
        .await?;
    ensure!(
        existing == mode,
        "Database contains {existing} data. Use a separate DATABASE_URL for {mode} mode."
    );
    if inserted == 1 && mode == "demo" {
        sqlx::raw_sql(include_str!("demo.sql"))
            .execute(&mut *tx)
            .await?;
    }
    if mode == "demo" {
        deposits::seed(&mut tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let url =
        env::var("DATABASE_URL").context("Set DATABASE_URL to a PostgreSQL connection URL")?;
    let beacon = env::var("BEACON_API_URL")
        .ok()
        .map(|u| u.trim().to_owned())
        .filter(|u| !u.is_empty());
    let mode = if beacon.is_some() { "live" } else { "demo" };
    let network = env::var("NETWORK_NAME").unwrap_or_else(|_| "Ethereum Mainnet".into());
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse::<u16>()
        .context("Invalid PORT")?;
    let mut options: PgConnectOptions = url.parse().context("Invalid DATABASE_URL")?;
    if let Some(path) = env::var_os("DATABASE_PASSWORD_FILE") {
        let password = std::fs::read_to_string(path).context("Reading database password")?;
        options = options.password(password.trim_end());
    }
    let pool = PgPoolOptions::new()
        .max_connections(12)
        .connect_with(options)
        .await
        .context("Connecting to PostgreSQL")?;
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["migrate"] {
        initialize(&pool, mode, &network).await?;
        sqlx::raw_sql(include_str!("service_grants.sql"))
            .execute(&pool)
            .await?;
        return Ok(());
    }
    if args == ["admin", "bootstrap"] {
        return admin::bootstrap_cli(&pool).await;
    }
    if args == ["indexer"] {
        ensure!(beacon.is_some(), "Set BEACON_API_URL for the live indexer");
        indexer::run(pool).await;
        anyhow::bail!("Beacon indexer stopped");
    }
    if args.is_empty() {
        initialize(&pool, mode, &network).await?;
        if beacon.is_some() {
            tokio::spawn(indexer::run(pool.clone()));
        }
    } else {
        ensure!(
            args == ["serve"],
            "Expected serve, indexer, migrate or admin bootstrap"
        );
    }
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    eprintln!(
        "PopcornScan API listening on {} ({mode})",
        listener.local_addr()?
    );
    let management = admin::router()
        .merge(admin_settings::router())
        .with_state(pool.clone());
    axum::serve(listener, api::router(pool).merge(management)).await?;
    Ok(())
}
