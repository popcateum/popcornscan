use serde_json::{Map, Value, json};
use sqlx::PgConnection;

pub(super) struct Contents {
    fields: Value,
    graffiti_text: Option<String>,
}

impl Contents {
    pub(super) fn parse(signed: &Value, deposits: usize) -> Self {
        let body = &signed["message"]["body"];
        let eth1 = &body["eth1_data"];
        let mut fields = Map::new();
        for (key, value) in [
            ("signature", &signed["signature"]),
            ("randao_reveal", &body["randao_reveal"]),
            ("graffiti", &body["graffiti"]),
            ("eth1_block_hash", &eth1["block_hash"]),
            ("eth1_deposit_root", &eth1["deposit_root"]),
            ("proposer_slashing_records", &body["proposer_slashings"]),
            ("attester_slashing_records", &body["attester_slashings"]),
            ("voluntary_exit_records", &body["voluntary_exits"]),
        ] {
            if !value.is_null() {
                fields.insert(key.to_owned(), value.clone());
            }
        }
        if let Ok(count) = super::number(&eth1["deposit_count"]) {
            fields.insert("eth1_deposit_count".to_owned(), json!(count));
        }
        fields.insert("deposits".to_owned(), json!(deposits));
        let graffiti_text = body["graffiti"].as_str().and_then(decode_graffiti);
        Self {
            fields: Value::Object(fields),
            graffiti_text,
        }
    }

    pub(super) async fn save(
        &self,
        conn: &mut PgConnection,
        root: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO block_contents(block_root,fields,graffiti_text) VALUES($1,$2,$3)
            ON CONFLICT(block_root) DO NOTHING",
        )
        .bind(root)
        .bind(sqlx::types::Json(&self.fields))
        .bind(&self.graffiti_text)
        .execute(conn)
        .await?;
        Ok(())
    }
}

fn decode_graffiti(raw: &str) -> Option<String> {
    let bytes = raw.strip_prefix("0x")?.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let decoded = bytes
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect::<Option<Vec<_>>>()?;
    Some(
        String::from_utf8_lossy(&decoded)
            .trim_end_matches('\0')
            .replace('\0', "�"),
    )
}
