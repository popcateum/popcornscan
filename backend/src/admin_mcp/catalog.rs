use super::*;
use rmcp::model::Tool;

pub(super) struct Definition {
    pub name: &'static str,
    pub description: &'static str,
    pub scope: &'static str,
    pub fields: &'static [&'static str],
    pub required: &'static [&'static str],
    pub mutation: bool,
}
const SETTINGS: &[&str] = &["operation", "arguments", "reason", "idempotency_key"];
macro_rules! entry {
    ($name:literal,$scope:literal,$desc:literal,$fields:expr,$required:expr,$write:literal) => {
        Definition {
            name: $name,
            scope: $scope,
            description: $desc,
            fields: $fields,
            required: $required,
            mutation: $write,
        }
    };
}
pub(super) static TOOLS: &[Definition] = &[
    entry!(
        "get_indexer_status",
        "monitor:read",
        "Read beacon node and indexer status.",
        &[],
        &[],
        false
    ),
    entry!(
        "get_operation_summary",
        "monitor:read",
        "Read recent operations and aggregate outcomes.",
        &[],
        &[],
        false
    ),
    entry!(
        "get_settings",
        "settings:read",
        "Read public branding and effective operating settings.",
        &[],
        &[],
        false
    ),
    entry!(
        "test_rpc",
        "settings:test",
        "Check a configured beacon node against this chain's genesis.",
        &["rpc"],
        &["rpc"],
        false
    ),
    entry!(
        "propose_settings_change",
        "settings:propose",
        "Submit a branding, indexing or beacon node change for human approval.",
        SETTINGS,
        SETTINGS,
        true
    ),
];
pub(super) fn scopes() -> Vec<&'static str> {
    let mut v = TOOLS.iter().map(|t| t.scope).collect::<Vec<_>>();
    v.sort_unstable();
    v.dedup();
    v
}
pub(super) fn validate_scopes(s: &[String]) -> Res<()> {
    if s.is_empty() || s.iter().any(|k| !scopes().contains(&k.as_str())) {
        return Err(bad("Select supported tool permissions"));
    }
    let has = |k: &str| s.iter().any(|v| v == k);
    for (k, required) in [
        ("settings:test", "settings:read"),
        ("settings:propose", "settings:read"),
    ] {
        if has(k) && !has(required) {
            return Err(bad(&format!("{k} requires {required}")));
        }
    }
    Ok(())
}
fn field(name: &str) -> Value {
    match name {
        "operation" => {
            json!({"type":"string","enum":["update_indexer","publish_branding","restore_branding"]})
        }
        "arguments" => {
            json!({"type":"object","description":"Operation-specific fields, including the revision shown by get_settings."})
        }
        "reason" => json!({"type":"string","minLength":1,"maxLength":1500}),
        "idempotency_key" => json!({"type":"string","minLength":8,"maxLength":100}),
        _ => json!({"type":"string","maxLength":160}),
    }
}
impl Definition {
    pub fn tool(&self) -> Tool {
        let properties = self
            .fields
            .iter()
            .map(|s| (s.to_string(), field(s)))
            .collect::<serde_json::Map<_, _>>();
        serde_json::from_value(json!({"name":self.name,"description":self.description,"inputSchema":{"type":"object","properties":properties,"required":self.required,"additionalProperties":false},"annotations":{"readOnlyHint":!self.mutation,"idempotentHint":true,"destructiveHint":self.mutation,"openWorldHint":false}})).expect("static MCP tool definition")
    }
    pub fn check(&self, args: &Value) -> Res<()> {
        let Some(map) = args.as_object() else {
            return Err(bad("Expected an arguments object"));
        };
        if self.required.iter().any(|k| !map.contains_key(*k))
            || map.keys().any(|k| !self.fields.contains(&k.as_str()))
        {
            return Err(bad("Unknown or missing tool arguments"));
        }
        for (key, value) in map {
            let schema = field(key);
            let valid = match schema["type"].as_str() {
                Some("object") => value.is_object(),
                _ => value.as_str().is_some_and(|s| {
                    !s.trim().is_empty()
                        && s.len() >= schema["minLength"].as_u64().unwrap_or(1) as usize
                        && s.len() <= schema["maxLength"].as_u64().unwrap_or(2000) as usize
                        && schema["enum"].as_array().is_none_or(|e| e.contains(value))
                }),
            };
            if !valid {
                return Err(bad(&format!("Invalid {key}")));
            }
        }
        Ok(())
    }
}
