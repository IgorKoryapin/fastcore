//! FastCore JSON parsing experiments.
//!
//! The SIMD path uses simd-json and intentionally exposes both a copy-including
//! API and an in-place API so benchmark results can distinguish parser cost
//! from the cost of obtaining a mutable input buffer.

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

/// Parse a UTF-8 JSON document into a serde_json::Value using serde_json.
pub fn parse_json(input: &str) -> Result<Value, JsonError> {
    serde_json::from_str(input).map_err(JsonError::Parse)
}

/// Serialize a JSON value into a compact JSON string using serde_json.
pub fn stringify_json(value: &Value) -> Result<String, JsonError> {
    serde_json::to_string(value).map_err(JsonError::Serialize)
}

/// Parse immutable input with simd-json, including the allocation and copy
/// needed to create the mutable buffer required by simd-json.
///
/// This is the end-to-end comparison for callers that own immutable input.
pub fn parse_json_simd(input: &[u8]) -> Result<Value, simd_json::Error> {
    let mut buffer = input.to_vec();
    parse_json_simd_in_place(&mut buffer)
}

/// Parse a caller-owned mutable JSON buffer with simd-json.
///
/// simd-json may modify the input while parsing (for example, while
/// unescaping strings). Callers that need to preserve the original bytes
/// should pass a copy. The benchmark suite measures both paths separately.
pub fn parse_json_simd_in_place(input: &mut [u8]) -> Result<Value, simd_json::Error> {
    simd_json::serde::from_slice::<Value>(input)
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

    #[test]
    fn simd_parser_matches_serde_json_for_unicode_and_escapes() {
        let input = r#"{"message":"line1\nline2","city":"Екатеринбург","emoji":"🚀","items":[1,true,null,2.5]}"#;
        let expected: Value = serde_json::from_slice(input.as_bytes()).unwrap();
        let actual = parse_json_simd(input.as_bytes()).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn simd_parser_rejects_invalid_json() {
        assert!(parse_json_simd(br#"{"broken": }"#).is_err());
    }

    #[test]
    fn simd_in_place_parser_matches_reference_parser() {
        let mut input = br#"{"escaped":"quote: \"","n":42}"#.to_vec();
        let expected: Value = serde_json::from_slice(&input).unwrap();
        let actual = parse_json_simd_in_place(&mut input).unwrap();
        assert_eq!(actual, expected);
    }
}
