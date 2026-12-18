//! Read the immutable environment prepared for this Cell. Empty is a value.
use std::{env, fmt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing(pub String);
impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing configuration key {}", self.0)
    }
}
impl std::error::Error for Missing {}

pub fn get(key: &str, default: &str) -> String {
    require(key).unwrap_or_else(|_| default.to_owned())
}
pub fn require(key: &str) -> Result<String, Missing> {
    if key.as_bytes().contains(&0) || key.contains('=') || key.is_empty() {
        return Err(Missing(key.to_owned()));
    }
    env::var(key).map_err(|_| Missing(key.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_default_is_not_written_back() {
        let key = "CELL_SDK_MISSING_CONFIG_TEST";
        assert_eq!(get(key, ""), "");
        assert_eq!(get(key, "fallback"), "fallback");
        assert_eq!(require(key), Err(Missing(key.into())));
    }
}
