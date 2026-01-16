// MIT License © 2025 Motohiro Suzuki

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct Source {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_index: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct Out {
    pub ok: bool,
    pub stage: String,
    pub source: Source,
    pub checks: Vec<Check>,
    pub derived: Value,
    pub errors: Vec<String>,
}

impl Out {
    pub fn fail(source: Source, errors: Vec<String>, checks: Vec<Check>) -> Self {
        Self {
            ok: false,
            stage: "163".to_string(),
            source,
            checks,
            derived: serde_json::json!({}),
            errors,
        }
    }

    pub fn ok_placeholder(source: Source, checks: Vec<Check>) -> Self {
        Self {
            ok: false, // Stage163-1 は “まだ未実装” のため false（ここ重要）
            stage: "163".to_string(),
            source,
            checks,
            derived: serde_json::json!({}),
            errors: vec!["not implemented: TLV/verify/derive".to_string()],
        }
    }
}
