use super::*;
use reqwest::Url;
use sqlx::PgConnection;

fn valid_alias(value: &str) -> bool {
    (1..=48).contains(&value.len())
        && value.starts_with(|c: char| c.is_ascii_lowercase())
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
}

fn endpoint_url(raw: &str) -> Result<String> {
    ensure!(raw.len() <= 2048, "Invalid Beacon REST URL.");
    let u = Url::parse(raw.trim())
        .ok()
        .context("Enter a valid Beacon REST base URL.")?;
    ensure!(
        matches!(u.scheme(), "http" | "https")
            && u.host().is_some()
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none(),
        "Use an HTTP(S) Beacon REST base URL without user information, query, or fragment."
    );
    Ok(u.as_str().trim_end_matches('/').to_owned())
}

fn default_url() -> Result<String> {
    let raw = std::env::var("BEACON_API_URL").unwrap_or_default();
    ensure!(
        !raw.trim().is_empty(),
        "RPC settings require a live beacon chain database."
    );
    endpoint_url(&raw)
}

pub(crate) async fn resolve(db: &mut PgConnection, alias: &str) -> Result<String> {
    ensure!(valid_alias(alias), "Invalid RPC alias.");
    if alias == "default" {
        return default_url();
    }
    sqlx::query_scalar("SELECT url FROM beacon_endpoints WHERE alias=$1")
        .bind(alias)
        .fetch_optional(db)
        .await?
        .context("Unknown RPC endpoint.")
}

pub(super) async fn aliases(pool: &PgPool) -> Result<Vec<String>> {
    let mut names = vec!["default".to_owned()];
    names.extend(
        sqlx::query_scalar::<_, String>("SELECT alias FROM beacon_endpoints ORDER BY alias")
            .fetch_all(pool)
            .await?,
    );
    Ok(names)
}

pub(super) async fn status(pool: &PgPool) -> Result<Value> {
    Ok(sqlx::query_scalar("SELECT jsonb_build_object(
        'desired', jsonb_build_object('revision',r.revision,'rpc',r.rpc),
        'indexed', jsonb_build_object('height',s.current_slot,'first',i.first_slot,'genesis',i.genesis_root,'mode',s.mode),
        'services', COALESCE((SELECT jsonb_agg(jsonb_build_object('service','indexer','revision',a.revision,'rpc',a.rpc,
            'appliedAt',a.applied_at,'lastSeen',a.seen_at,'error',a.error,'online',a.seen_at>now()-interval '1 minute')) FROM beacon_runtime_status a),'[]'::jsonb))
        FROM beacon_runtime r JOIN chain_state s USING(id) LEFT JOIN indexer_state i USING(id) WHERE r.id=1")
        .fetch_one(pool).await?)
}

async fn probe(db: &mut PgConnection, alias: &str, url: &str) -> Result<Value> {
    let (spec, height) = crate::indexer::probe_endpoint(db, url, alias == "default").await?;
    Ok(json!({"rpc":alias,"height":height,"genesis":spec.genesis_root}))
}

pub(super) async fn test(pool: &PgPool, alias: &str) -> Result<Value> {
    let mut db = pool.acquire().await?;
    let url = resolve(&mut db, alias).await?;
    probe(&mut db, alias, &url).await
}

pub(super) async fn register(tx: &mut Transaction<'_, Postgres>, args: &Value) -> Result<Value> {
    fields(args, &["alias", "url"])?;
    let alias = args["alias"].as_str().context("Enter an RPC alias.")?;
    ensure!(
        alias != "default" && valid_alias(alias),
        "Use a unique alias of 1–48 lowercase letters, digits, underscores or hyphens starting with a letter."
    );
    let url = endpoint_url(args["url"].as_str().context("Enter a Beacon REST URL.")?)?;
    probe(tx, alias, &url).await?;
    let inserted = sqlx::query(
        "INSERT INTO beacon_endpoints(alias,url) VALUES ($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(alias)
    .bind(&url)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    ensure!(inserted == 1, "That RPC alias is already registered.");
    Ok(json!({"rpc":alias}))
}

pub(super) async fn update(tx: &mut Transaction<'_, Postgres>, args: &Value) -> Result<Value> {
    fields(args, &["rpc"])?;
    let expected = expected(args)?;
    let alias = args["rpc"].as_str().context("Choose a registered RPC.")?;
    let url = resolve(tx, alias).await?;
    probe(tx, alias, &url).await?;
    let revision: i64 = sqlx::query_scalar("UPDATE beacon_runtime SET rpc=$1, revision=revision+1 WHERE id=1 AND revision=$2 RETURNING revision")
        .bind(alias).bind(expected).fetch_optional(&mut **tx).await?.context("RPC settings changed. Reload before saving.")?;
    Ok(json!({"revision":revision,"rpc":alias}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoint_rules_allow_development_nodes_and_keep_credentials_private() {
        assert!(valid_alias("local-2"));
        assert!(!valid_alias("http://node"));
        assert_eq!(
            endpoint_url("http://host.docker.internal:13500/").unwrap(),
            "http://host.docker.internal:13500"
        );
        assert!(endpoint_url("https://name:pass@example.org").is_err());
        assert!(endpoint_url("https://example.org/path?token=secret").is_err());
        assert!(endpoint_url("file:///example").is_err());
    }
}
