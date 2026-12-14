//! FastCore's initial JSON primitives. The benchmark lab measures these before
//! we commit to a public API or add language bindings.

use serde_json::Value;
use std::fmt;

#[derive(Debug)]
pub enum JsonError {
    Parse(serde_json::Error),
    Serialize(serde_json::Error),
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(err) => write!(f, "JSON parse error: {err}"),
            Self::Serialize(err) => write!(f, "JSON serialization error: {err}"),
        }
    }
}

impl std::error::Error for JsonError {}

/// Parse a UTF-8 JSON document into a `serde_json::Value`.
pub fn parse_json(input: &str) -> Result<Value, JsonError> {
    serde_json::from_str(input).map_err(JsonError::Parse)
}

/// Serialize a JSON value into a compact JSON string.
pub fn stringify_json(value: &Value) -> Result<String, JsonError> {
    serde_json::to_string(value).map_err(JsonError::Serialize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_unicode_json() {
        let input = r#"{"name":"Привет 🌍","items":[1,true,null,{"x":2.5}]}"#;
        let value = parse_json(input).unwrap();
        assert_eq!(value["name"], "Привет 🌍");
        assert_eq!(value["items"][3]["x"], 2.5);
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(parse_json(r#"{"broken": }"#).is_err());
    }

    #[test]
    fn round_trip_preserves_json_semantics() {
        let input = r#"{"z":null,"a":[1,"тест",false]}"#;
        let parsed = parse_json(input).unwrap();
        let encoded = stringify_json(&parsed).unwrap();
        assert_eq!(parse_json(&encoded).unwrap(), parsed);
    }
}
