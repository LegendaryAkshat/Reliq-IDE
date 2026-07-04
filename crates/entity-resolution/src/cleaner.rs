use regex::Regex;
use std::sync::LazyLock;

static NOISE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^cbl-|^pgm-|^copy-|-pgm$|-cpy$|-t$").unwrap()
});
static CHAR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[^a-zA-Z0-9]").unwrap()
});

/// Clean a raw identifier:
/// 1. Convert to uppercase.
/// 2. Remove common mainframe prefixes/suffixes (e.g., "CBL-", "-PGM").
/// 3. Strip non-alphanumeric noise (hyphens, spaces, underscores).
pub fn clean(id: &str) -> String {
    let upper = id.trim().to_uppercase();
    let stripped_noise = NOISE_RE.replace_all(&upper, "");
    let cleaned_chars = CHAR_RE.replace_all(&stripped_noise, "");
    cleaned_chars.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_identifier() {
        assert_eq!(clean("CBL-ATM-WITDL-PGM"), "ATMWITDL");
        assert_eq!(clean("  atm_witdl  "), "ATMWITDL");
        assert_eq!(clean("ATM-WITDL-T"), "ATMWITDL");
        assert_eq!(clean("COPY-ATMDATA-CPY"), "ATMDATA");
    }
}
