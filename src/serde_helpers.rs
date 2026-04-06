//! Permissive serde deserializers for mainnet-cash API responses.
//!
//! The API is inconsistent about returning numbers vs strings.
//! These helpers handle both transparently.

use serde::de;

/// Deserialize f64 from number or string.
pub fn f64_permissive<'de, D>(deserializer: D) -> Result<f64, D::Error>
where D: de::Deserializer<'de> {
    struct V;
    impl<'de> de::Visitor<'de> for V {
        type Value = f64;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("number or string") }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<f64, E> { Ok(v) }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<f64, E> { Ok(v as f64) }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<f64, E> { Ok(v as f64) }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<f64, E> { v.parse().map_err(de::Error::custom) }
    }
    deserializer.deserialize_any(V)
}

/// Deserialize Option<f64> from number, string, or null.
pub fn option_f64_permissive<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where D: de::Deserializer<'de> {
    struct V;
    impl<'de> de::Visitor<'de> for V {
        type Value = Option<f64>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("number, string, or null") }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<Option<f64>, E> { Ok(Some(v)) }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Option<f64>, E> { Ok(Some(v as f64)) }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Option<f64>, E> { Ok(Some(v as f64)) }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<Option<f64>, E> { Ok(Some(v.parse().map_err(de::Error::custom)?)) }
        fn visit_none<E: de::Error>(self) -> Result<Option<f64>, E> { Ok(None) }
        fn visit_unit<E: de::Error>(self) -> Result<Option<f64>, E> { Ok(None) }
    }
    deserializer.deserialize_any(V)
}
