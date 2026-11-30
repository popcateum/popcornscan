use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};

pub(super) async fn run(cfg: &PgPool, actor: &str, name: &str, args: &Value) -> AdminResult<Value> {
    if name == "get_settings_proposal" {
        let id = args["proposal_id"]
            .as_str()
            .ok_or_else(|| bad("Missing proposal ID."))?;
        let mut values: Value =
            sqlx::query_scalar("SELECT arguments FROM admin_setting_proposals WHERE id::text=$1")
                .bind(id)
                .fetch_optional(cfg)
                .await
                .map_err(db)?
                .ok_or_else(|| bad("Unknown proposal."))?;
        for field in ["siteLogo", "chainLogo", "favicon"] {
            if let Some(encoded) = values[field].as_str() {
                let bytes = STANDARD
                    .decode(encoded)
                    .ok()
                    .filter(|b| b.len() <= 131072)
                    .and_then(|b| crate::admin_settings::static_webp(&b))
                    .ok_or_else(|| bad("This proposal contains an invalid image."))?;
                values[field] = json!(format!("data:image/webp;base64,{}", STANDARD.encode(bytes)));
            }
        }
        return Ok(values);
    }
    if name == "list_proposals" {
        let items:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',id,'actor',actor,'operation',operation,'reason',reason,'status',status,'arguments',arguments-'siteLogo'-'chainLogo'-'favicon','assets',array_remove(ARRAY[CASE WHEN arguments?'siteLogo' THEN 'Site logo' END,CASE WHEN arguments?'chainLogo' THEN 'Chain logo' END,CASE WHEN arguments?'favicon' THEN 'Favicon' END],NULL),'at',created_at,'decidedBy',decided_by,'decisionReason',decision_reason) FROM admin_setting_proposals ORDER BY (status='pending') DESC,created_at DESC LIMIT 100").fetch_all(cfg).await.map_err(db)?;
        return Ok(json!({"items":items}));
    }
    let reason = args["reason"].as_str().unwrap_or("").trim();
    if reason.is_empty() || reason.len() > 1500 {
        return Err(bad("Enter a reason of up to 1500 bytes."));
    }
    if name == "propose_settings_change" {
        let mut tx = cfg.begin().await.map_err(db)?;
        let proposal = submit(&mut tx, actor, args, reason).await?;
        tx.commit().await.map_err(db)?;
        return Ok(proposal);
    }
    let id = args["proposal_id"]
        .as_str()
        .ok_or_else(|| bad("Missing proposal ID."))?;
    let decision = args["decision"]
        .as_str()
        .filter(|v| matches!(*v, "approve" | "reject"))
        .ok_or_else(|| bad("Select a decision."))?;
    let mut tx = cfg.begin().await.map_err(db)?;
    let (operation, arguments, proposer, version, status): (String, Value, String, Option<i64>, String) =
        sqlx::query_as("SELECT operation,arguments,actor,connection_version,status FROM admin_setting_proposals WHERE id::text=$1 FOR UPDATE")
        .bind(id).fetch_optional(&mut *tx).await.map_err(db)?.ok_or_else(|| bad("Unknown proposal."))?;
    if status != "pending" {
        return Err(conflict("Proposal already decided."));
    }
    let (status, result) = if decision == "approve" {
        if let Some(connection) = proposer.strip_prefix("ai:") {
            let allowed:Option<bool> = sqlx::query_scalar("SELECT p.enabled AND c.enabled AND c.version=$2 AND c.expires_at>now() AND 'settings:propose'=ANY(c.scopes) FROM mcp_policy p,mcp_connections c WHERE c.id::text=$1 FOR SHARE OF p,c")
                .bind(connection).bind(version).fetch_optional(&mut *tx).await.map_err(db)?;
            if allowed != Some(true) {
                return Err(conflict(
                    "The originating agent or its permissions changed. Request a new proposal.",
                ));
            }
        }
        (
            "approved",
            crate::admin_settings::apply(&mut tx, actor, &operation, &arguments)
                .await
                .map_err(domain)?,
        )
    } else {
        ("rejected", Value::Null)
    };
    sqlx::query("UPDATE admin_setting_proposals SET status=$2,decided_by=$3,decision_reason=$4,decided_at=now() WHERE id::text=$1").bind(id).bind(status).bind(actor).bind(reason).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(json!({"id":id,"status":status,"result":result}))
}

// Agent calls use the same transaction for the proposal, the daily quota and the replay record.
pub(super) async fn submit(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: &str,
    args: &Value,
    reason: &str,
) -> AdminResult<Value> {
    let op = args["operation"].as_str().unwrap_or("");
    let fields: &[&str] = match op {
        "update_indexer" => &["rpc"],
        "publish_branding" => &[
            "headerTitle",
            "displayName",
            "currencySymbol",
            "siteLogo",
            "chainLogo",
            "favicon",
        ],
        "restore_branding" => &["restoreRevision"],
        _ => return Err(bad("Unknown setting.")),
    };
    let arguments = &args["arguments"];
    let obj = arguments
        .as_object()
        .ok_or_else(|| bad("Provide settings."))?;
    if !arguments["expectedRevision"]
        .as_i64()
        .is_some_and(|v| v > 0)
        || obj.len() < 2
        || !obj
            .keys()
            .all(|k| k == "expectedRevision" || fields.contains(&k.as_str()))
    {
        return Err(bad("Provide the current revision and supported settings."));
    }
    for (field, value) in obj {
        let valid = match field.as_str() {
            "rpc" => value.as_str().is_some_and(|s| {
                !s.is_empty()
                    && s.len() <= 100
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            }),
            "restoreRevision" | "expectedRevision" => value.as_i64().is_some_and(|n| n > 0),
            "siteLogo" | "chainLogo" | "favicon" => {
                value.is_null()
                    || value
                        .as_str()
                        .filter(|s| s.len() <= 174_764)
                        .and_then(|s| STANDARD.decode(s).ok())
                        .and_then(|img| crate::admin_settings::static_webp(&img))
                        .is_some()
            }
            _ => {
                value.is_null()
                    || value
                        .as_str()
                        .is_some_and(|s| s.len() <= 150 && !s.chars().any(char::is_control))
            }
        };
        if !valid {
            return Err(bad("Invalid proposed setting value."));
        }
    }
    let key = args["idempotency_key"]
        .as_str()
        .filter(|s| (8..=120).contains(&s.len()))
        .ok_or_else(|| bad("Provide a request key."))?;
    let ans:Option<String>=sqlx::query_scalar("INSERT INTO admin_setting_proposals AS p(actor,request_key,operation,arguments,reason,connection_version) VALUES($1,$2,$3,$4,$5,(SELECT version FROM mcp_connections WHERE 'ai:' || id::text=$1)) ON CONFLICT(actor,request_key) DO UPDATE SET actor=excluded.actor WHERE p.arguments=excluded.arguments AND p.operation=excluded.operation AND p.reason=excluded.reason RETURNING id::text").bind(actor).bind(key).bind(op).bind(arguments).bind(reason).fetch_optional(&mut **tx).await.map_err(db)?;
    Ok(json!({"id":ans.ok_or_else(||conflict("Request key conflict."))?}))
}
