use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use serde_json::{Value, json};
use sqlx::PgPool;

mod auth;
mod proposals;
pub type AdminResult<T> = Result<T, (StatusCode, String)>;

fn bad(msg: &str) -> (StatusCode, String) {
    (StatusCode::BAD_REQUEST, msg.to_owned())
}
fn conflict(msg: &str) -> (StatusCode, String) {
    (StatusCode::CONFLICT, msg.to_owned())
}
fn internal() -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "The operation could not be completed.".into(),
    )
}
fn unauthorized() -> (StatusCode, String) {
    (
        StatusCode::UNAUTHORIZED,
        "Sign in with a valid administrator account.".into(),
    )
}
fn forbidden() -> (StatusCode, String) {
    (
        StatusCode::FORBIDDEN,
        "Your role cannot run this operation.".into(),
    )
}
fn db(error: sqlx::Error) -> (StatusCode, String) {
    eprintln!(
        "Administration database operation failed ({:?})",
        error.as_database_error().and_then(|e| e.code())
    );
    internal()
}
fn domain(e: anyhow::Error) -> (StatusCode, String) {
    if e.downcast_ref::<sqlx::Error>().is_some() || e.downcast_ref::<reqwest::Error>().is_some() {
        return internal();
    }
    let message = e.to_string();
    let lower = message.to_ascii_lowercase();
    if [
        "stale",
        "conflict",
        "already",
        "changed",
        "claimed",
        "currently assigned",
        "version mismatch",
    ]
    .iter()
    .any(|s| lower.contains(s))
    {
        return conflict(&message);
    }
    if ["forbidden", "permission", "requires a human"]
        .iter()
        .any(|s| lower.contains(s))
    {
        return forbidden();
    }
    bad(&message)
}
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/api/admin/session", get(auth::me))
        .route("/api/admin/login", post(auth::login))
        .route("/api/admin/logout", post(auth::logout))
        .route("/api/admin/setup", post(auth::setup))
        .route("/api/admin/op/{name}", post(human_call))
        .layer(DefaultBodyLimit::max(1536 * 1024))
        .route_layer(axum::middleware::map_response(
            |mut response: axum::response::Response| async {
                response.headers_mut().insert(
                    axum::http::header::CACHE_CONTROL,
                    axum::http::HeaderValue::from_static("no-store"),
                );
                response
            },
        ))
        .merge(crate::admin_mcp::router())
}
pub async fn bootstrap_cli(pool: &PgPool) -> anyhow::Result<()> {
    let origin = crate::admin_mcp::public_origin().map_err(anyhow::Error::msg)?;
    let t = auth::bootstrap(pool)
        .await
        .map_err(|(_, msg)| anyhow::anyhow!(msg))?;
    println!("{origin}/admin/setup#{t}");
    Ok(())
}

const SETTINGS: &[&str] = &[
    "get_settings",
    "get_indexer_status",
    "test_rpc",
    "register_rpc",
    "publish_branding",
    "restore_branding",
    "update_indexer",
];
fn required_role(name: &str) -> Option<u8> {
    Some(match name {
        "get_dashboard" | "get_indexer_status" | "get_operation_summary" => 0,
        "list_proposals" | "get_settings_proposal" => 1,
        "list_admins"
        | "invite_admin"
        | "set_admin_enabled"
        | "get_audit"
        | "get_settings"
        | "test_rpc"
        | "register_rpc"
        | "publish_branding"
        | "restore_branding"
        | "update_indexer"
        | "propose_settings_change"
        | "decide_settings_proposal"
        | "mcp_manage_list"
        | "mcp_manage_global"
        | "mcp_manage_create"
        | "mcp_manage_update"
        | "mcp_manage_token"
        | "mcp_manage_pause"
        | "mcp_manage_resume"
        | "mcp_manage_revoke"
        | "mcp_manage_revoke_token"
        | "mcp_manage_consent_info"
        | "mcp_manage_consent" => 2,
        _ => return None,
    })
}
async fn human_call(
    State(cfg): State<PgPool>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Json(args): Json<Value>,
) -> AdminResult<Json<Value>> {
    let u = auth::session(&cfg, &headers).await?;
    let level = match u.role.as_str() {
        "owner" => 2,
        "reviewer" => 1,
        _ => 0,
    };
    if level < required_role(&name).ok_or_else(|| bad("Unknown operation."))? {
        return Err(forbidden());
    }
    let actor = u.actor();
    if name.starts_with("mcp_manage_")
        || matches!(
            name.as_str(),
            "list_admins" | "invite_admin" | "set_admin_enabled"
        )
    {
        let id = log_start(&cfg, &actor, &name, &args).await?;
        let result = if name.starts_with("mcp_manage_") {
            crate::admin_mcp::management(&cfg, &actor, &name, &args).await
        } else {
            auth::accounts(&cfg, &u, &name, &args).await
        };
        log_finish(&cfg, id, &result).await?;
        return result.map(Json);
    }
    execute(&cfg, &actor, &name, &args).await.map(Json)
}
pub async fn mcp_call(
    cfg: &PgPool,
    connection_id: &str,
    name: &str,
    args: Value,
) -> AdminResult<Value> {
    if !matches!(
        name,
        "get_indexer_status" | "get_operation_summary" | "get_settings" | "test_rpc"
    ) {
        return Err(forbidden());
    }
    execute(cfg, &format!("ai:{connection_id}"), name, &args).await
}
pub(crate) async fn submit_agent_proposal(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    connection_id: &str,
    args: &Value,
) -> AdminResult<Value> {
    let actor = format!("ai:{connection_id}");
    let reason = args["reason"].as_str().unwrap_or("").trim();
    if reason.is_empty() || reason.len() > 1500 {
        return Err(bad("Enter a reason of up to 1500 bytes."));
    }
    let result = proposals::submit(tx, &actor, args, reason).await;
    let status = result
        .as_ref()
        .err()
        .map(|e| format!("error_{}", e.0.as_u16()))
        .unwrap_or_else(|| "ok".to_owned());
    sqlx::query(
        "INSERT INTO admin_audit(actor,operation,status) VALUES($1,'propose_settings_change',$2)",
    )
    .bind(actor)
    .bind(status)
    .execute(&mut **tx)
    .await
    .map_err(db)?;
    result
}
async fn log_start(cfg: &PgPool, actor: &str, name: &str, args: &Value) -> AdminResult<i64> {
    // Store identifiers only. Arguments may contain RPC credentials or artwork.
    let subject = match name {
        "get_settings_proposal" | "decide_settings_proposal" => args["proposal_id"].as_str(),
        name if name.starts_with("mcp_manage_") => args["id"].as_str(),
        "set_admin_enabled" => args["login"].as_str(),
        _ => None,
    }
    .unwrap_or("")
    .chars()
    .take(100)
    .collect::<String>();
    sqlx::query_scalar("INSERT INTO admin_audit(actor,operation,status,subject) VALUES($1,$2,'started',$3) RETURNING id")
    .bind(actor).bind(name).bind(subject).fetch_one(cfg).await.map_err(db)
}
async fn log_finish(cfg: &PgPool, id: i64, res: &AdminResult<Value>) -> AdminResult<()> {
    sqlx::query("UPDATE admin_audit SET status=$2 WHERE id=$1")
        .bind(id)
        .bind(match res {
            Ok(_) => "ok".into(),
            Err((code, _)) => format!("error_{}", code.as_u16()),
        })
        .execute(cfg)
        .await
        .map_err(db)?;
    Ok(())
}
pub(crate) async fn execute(
    cfg: &PgPool,
    actor: &str,
    name: &str,
    args: &Value,
) -> AdminResult<Value> {
    if !args.is_object() {
        return Err(bad("Arguments must be a JSON object."));
    }
    let id = log_start(cfg, actor, name, args).await?;
    let result = if SETTINGS.contains(&name) {
        crate::admin_settings::operation(cfg, actor, name, args)
            .await
            .map_err(domain)
    } else if matches!(
        name,
        "list_proposals"
            | "get_settings_proposal"
            | "propose_settings_change"
            | "decide_settings_proposal"
    ) {
        proposals::run(cfg, actor, name, args).await
    } else if name == "get_dashboard" {
        dashboard(cfg).await
    } else if name == "get_audit" || name == "get_operation_summary" {
        history(cfg, name, args).await
    } else {
        Err(bad("Unknown operation."))
    };
    log_finish(cfg, id, &result).await?;
    result
}
async fn history(cfg: &PgPool, name: &str, args: &Value) -> AdminResult<Value> {
    let page = args["page"].as_i64().unwrap_or(1).clamp(1, 100_000);
    if name == "get_operation_summary" {
        let counts:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('operation',operation,'status',status,'count',count(*),'source',CASE WHEN actor LIKE 'ai:%' THEN 'AI' ELSE 'staff' END) FROM admin_audit WHERE occurred_at>=now()-interval '24 hours' GROUP BY operation,status,CASE WHEN actor LIKE 'ai:%' THEN 'AI' ELSE 'staff' END ORDER BY count(*) DESC LIMIT 100").fetch_all(cfg).await.map_err(db)?;
        return Ok(json!({"last24Hours":counts}));
    }
    let mut rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'actor',actor,'operation',operation,'subject',subject,'status',status,'at',occurred_at) FROM admin_audit ORDER BY id DESC LIMIT 51 OFFSET $1").bind((page-1)*50).fetch_all(cfg).await.map_err(db)?;
    let more = rows.len() > 50;
    rows.truncate(50);
    Ok(json!({"items":rows,"page":page,"hasMore":more}))
}
async fn dashboard(cfg: &PgPool) -> AdminResult<Value> {
    let stats = sqlx::query_scalar("SELECT jsonb_build_object(
        'settingsProposals', (SELECT count(*) FROM admin_setting_proposals WHERE status='pending'),
        'activeAgents', (SELECT count(*) FROM mcp_connections WHERE enabled AND expires_at>now() AND (SELECT enabled FROM mcp_policy)),
        'admins',(SELECT count(*) FROM admin_users WHERE enabled))")
        .fetch_one(cfg).await.map_err(db)?;
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roles_cover_settings_and_reserve_publication_for_owners() {
        for &name in SETTINGS {
            assert!(required_role(name).is_some());
        }
        for name in [
            "register_rpc",
            "publish_branding",
            "update_indexer",
            "decide_settings_proposal",
            "mcp_manage_token",
        ] {
            assert_eq!(required_role(name), Some(2));
        }
        assert_eq!(required_role("arbitrary_command"), None);
    }
}
