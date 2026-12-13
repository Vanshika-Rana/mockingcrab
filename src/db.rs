use serde_json::{Map, Value};
use std::path::Path;
use thiserror::Error;

pub type Data = Map<String, Value>;

#[derive(Debug, Error)]
pub enum LoadError{
     #[error("could not read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("{path} is not valid JSON: {source}")]
    BadJson {
        path: String,
        source: serde_json::Error,
    },
    #[error("{0} must be a JSON object at the top, like {{ \"users\": [] }}")]
    NotAnObject(String),
}
pub fn load(path: &Path) -> Result<Data, LoadError> {
    let shown = path.display().to_string();

    let text = std::fs::read_to_string(path).map_err(|source| LoadError::Read {
        path: shown.clone(),
        source,
    })?;

    let value: Value = serde_json::from_str(&text).map_err(|source| LoadError::BadJson {
        path: shown.clone(),
        source,
    })?;

    match value {
        Value::Object(map) => Ok(map),
        _ => Err(LoadError::NotAnObject(shown)),
    }
}
fn id_matches(item: &Value, id: &str) -> bool {
    match item.get("id") {
        Some(Value::Number(n)) => n.to_string() == id,
        Some(Value::String(s)) => s == id,
        _ => false,
    }
}
pub fn find_by_id<'a>(items: &'a [Value], id: &str) -> Option<&'a Value> {
    items.iter().find(|item| id_matches(item, id))
}
pub fn position_of(items: &[Value], id: &str) -> Option<usize> {
    items.iter().position(|item| id_matches(item, id))
}
pub fn next_id(items: &[Value]) -> u64 {
    items
        .iter()
        .filter_map(|item| item.get("id")?.as_u64())
        .max()
        .map_or(1, |biggest| biggest + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_number_and_text_ids() {
        let items = vec![json!({"id": 1, "name": "Asha"}), json!({"id": "x9"})];
        assert_eq!(find_by_id(&items, "1").unwrap()["name"], "Asha");
        assert!(find_by_id(&items, "x9").is_some());
        assert!(find_by_id(&items, "42").is_none());
    }

    #[test]
    fn next_id_counts_up() {
        assert_eq!(next_id(&[]), 1);
        let items = vec![json!({"id": 3}), json!({"id": 7}), json!({"id": "abc"})];
        assert_eq!(next_id(&items), 8);
    }

    #[test]
    fn position_finds_index() {
        let items = vec![json!({"id": 1}), json!({"id": 2})];
        assert_eq!(position_of(&items, "2"), Some(1));
        assert_eq!(position_of(&items, "5"), None);
    }
}