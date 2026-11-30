use super::*;

fn strings(value: &Value) -> Res<Vec<String>> {
    let Some(items) = value.as_array() else {
        return Err(bad("Expected a list of permissions or filters"));
    };
    if items.len() > 32 {
        return Err(bad("Too many entries"));
    }
    let mut out = Vec::new();
    for x in items {
        let s = x
            .as_str()
            .filter(|s| !s.is_empty() && s.len() <= 80 && !s.chars().any(char::is_control))
            .ok_or_else(|| bad("Invalid list item"))?;
        out.push(s.to_owned())
    }
    out.sort();
    out.dedup();
    Ok(out)
}
pub(super) async fn run(cfg: &PgPool, _actor: &str, name: &str, a: &Value) -> Res<Value> {
    if name == "mcp_manage_consent_info" || name == "mcp_manage_consent" {
        return oauth::consent(cfg, name, a).await;
    }
    if name == "mcp_manage_list" {
        let connections: Vec<Value> = sqlx::query_scalar(
            "SELECT jsonb_build_object('id',c.id,'version',c.version,'name',c.name,'enabled',c.enabled,
             'scopes',c.scopes,'dailyLimit',c.daily_limit,'redirectUri',c.redirect_uri,'expiresAt',c.expires_at,
             'lastUsedAt',r.last_used_at,'tokens',coalesce((
               SELECT jsonb_agg(jsonb_build_object('id',t.id,'expiresAt',greatest(t.expires_at,t.refresh_expires_at),
                 'oauth',t.refresh_hash IS NOT NULL) ORDER BY t.created_at DESC)
               FROM mcp_credentials t WHERE t.connection_id=c.id AND NOT t.revoked AND t.version=c.version
                 AND greatest(t.expires_at,t.refresh_expires_at)>now()),'[]'))
             FROM mcp_connections c LEFT JOIN mcp_rate r ON r.connection_id=c.id ORDER BY c.created_at DESC"
        ).fetch_all(cfg).await?;
        let enabled: bool = sqlx::query_scalar("SELECT enabled FROM mcp_policy")
            .fetch_one(cfg)
            .await?;
        let recent:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('at',u.created_at,'name',c.name,'tool',u.tool,'status',u.status) FROM mcp_calls u JOIN mcp_connections c ON c.id=u.connection_id ORDER BY u.id DESC LIMIT 30").fetch_all(cfg).await?;
        return Ok(
            json!({"enabled":enabled,"connections":connections,"availableScopes":catalog::scopes(),"endpoint":format!("{}/mcp",origin()?),"recent":recent}),
        );
    }
    if name == "mcp_manage_global" {
        let enabled = a["enabled"]
            .as_bool()
            .ok_or_else(|| bad("Expected enabled flag"))?;
        let mut tx = cfg.begin().await?;
        sqlx::query("UPDATE mcp_policy SET enabled=$1")
            .bind(enabled)
            .execute(&mut *tx)
            .await?;
        if !enabled {
            sqlx::query("UPDATE mcp_connections SET version=version+1")
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        return Ok(json!({"enabled":enabled}));
    }
    if matches!(name, "mcp_manage_create" | "mcp_manage_update") {
        let title = string(a, "name", 100)?;
        let scopes = strings(&a["scopes"])?;
        catalog::validate_scopes(&scopes)?;
        let days = a["days"].as_i64().unwrap_or(30);
        let quota = a["daily_limit"].as_i64().unwrap_or(20);
        if !(1..=365).contains(&days) || !(0..=1000).contains(&quota) {
            return Err(bad("Invalid expiry or daily write limit"));
        }
        let redirect = a["redirect_uri"].as_str().filter(|s| !s.is_empty());
        if let Some(raw) = redirect
            && (raw.len() > 2048
                || checked_url(raw).is_none()
                || Url::parse(raw).ok().is_some_and(|u| {
                    u.query_pairs()
                        .any(|(n, _)| matches!(n.as_ref(), "code" | "state" | "error"))
                }))
        {
            return Err(bad("Use an exact HTTPS callback or loopback HTTP callback"));
        }
        if name == "mcp_manage_update" {
            let id = uuid(string(a, "id", 36)?)?;
            let version = a["expected_version"]
                .as_i64()
                .ok_or_else(|| bad("Expected the current connection version"))?;
            let changed=sqlx::query("UPDATE mcp_connections SET name=$2,scopes=$3,redirect_uri=$4,daily_limit=$5,expires_at=now()+make_interval(days=>$6),version=version+1 WHERE id::text=$1 AND version=$7")
                .bind(id).bind(title).bind(scopes).bind(redirect).bind(quota as i32).bind(days as i32).bind(version).execute(cfg).await?.rows_affected();
            if changed == 0 {
                return Err(ErrMcp(
                    StatusCode::CONFLICT,
                    "Connection changed; reload before saving".into(),
                ));
            }
            return Ok(json!({"id":id}));
        }
        let id:String=sqlx::query_scalar("INSERT INTO mcp_connections(name,scopes,redirect_uri,daily_limit,expires_at) VALUES($1,$2,$3,$4,now()+make_interval(days=>$5)) RETURNING id::text")
            .bind(title).bind(scopes).bind(redirect).bind(quota as i32).bind(days as i32).fetch_one(cfg).await?;
        return Ok(json!({"id":id}));
    }
    let id = uuid(string(a, "id", 36)?)?;
    let mut tx = cfg.begin().await?;
    let global = sqlx::query_scalar::<_, bool>("SELECT enabled FROM mcp_policy FOR SHARE")
        .fetch_one(&mut *tx)
        .await?;
    let c=sqlx::query("SELECT scopes,version,enabled AND expires_at>now() AS active FROM mcp_connections WHERE id::text=$1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?.ok_or_else(missing)?;
    let result = match name {
        "mcp_manage_token" => {
            let hours = a["hours"].as_i64().unwrap_or(24);
            if !(1..=2160).contains(&hours) {
                return Err(bad("Token expiry must be 1–2160 hours"));
            }
            if !global || !c.get::<bool, _>("active") {
                return Err(denied("Connection is paused or expired"));
            }
            let token = oauth::issue(
                &mut tx,
                id,
                c.get("version"),
                c.get("scopes"),
                hours as i32 * 3600,
                None,
                None,
            )
            .await?;
            json!({"token":token["access_token"],"expiresIn":token["expires_in"],"id":token["id"]})
        }
        "mcp_manage_pause" | "mcp_manage_resume" | "mcp_manage_revoke" => {
            let enabled = name == "mcp_manage_resume";
            sqlx::query(
                "UPDATE mcp_connections SET enabled=$2,version=version+1 WHERE id::text=$1",
            )
            .bind(id)
            .bind(enabled)
            .execute(&mut *tx)
            .await?;
            json!({"id":id,"enabled":enabled})
        }
        "mcp_manage_revoke_token" => {
            let tid = uuid(string(a, "token_id", 36)?)?;
            let n=sqlx::query("UPDATE mcp_credentials SET revoked=true WHERE connection_id::text=$1 AND family=(SELECT family FROM mcp_credentials WHERE id::text=$2 AND connection_id::text=$1)").bind(id).bind(tid).execute(&mut *tx).await?.rows_affected();
            if n == 0 {
                return Err(missing());
            }
            json!({"revoked":true})
        }
        _ => return Err(missing()),
    };
    tx.commit().await?;
    Ok(result)
}
