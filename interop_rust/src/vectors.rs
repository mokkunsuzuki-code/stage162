// MIT License © 2025 Motohiro Suzuki

use serde_json::Value;

pub fn pick_case(root: Value, case_index: u32) -> Result<Value, String> {
    // Supports:
    // - root as list (cases)
    // - root wrapper: vectors/cases/tests -> list
    // - root as dict (single case)
    match root {
        Value::Array(arr) => {
            if arr.is_empty() {
                return Err("json list is empty".to_string());
            }
            let i = case_index as usize;
            if i >= arr.len() {
                return Err(format!("case_index out of range: {} (len={})", i, arr.len()));
            }
            Ok(arr[i].clone())
        }
        Value::Object(obj) => {
            for k in ["vectors", "cases", "tests"] {
                if let Some(Value::Array(arr)) = obj.get(k) {
                    if arr.is_empty() {
                        return Err(format!("json wrapper '{}' list is empty", k));
                    }
                    let i = case_index as usize;
                    if i >= arr.len() {
                        return Err(format!("case_index out of range: {} (len={})", i, arr.len()));
                    }
                    return Ok(arr[i].clone());
                }
            }
            Ok(Value::Object(obj))
        }
        other => Err(format!("unsupported json root type: {:?}", other)),
    }
}
