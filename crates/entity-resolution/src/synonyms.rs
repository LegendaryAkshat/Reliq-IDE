use std::collections::HashMap;
use std::sync::LazyLock;

static SYNONYM_MAP: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    // Common COBOL/JCL abbreviations to full business terms
    m.insert("WITDL", "WITHDRAWAL");
    m.insert("WTHDRW", "WITHDRAWAL");
    m.insert("DEP", "DEPOSIT");
    m.insert("BAL", "BALANCE");
    m.insert("ACCT", "ACCOUNT");
    m.insert("PGM", "PROGRAM");
    m.insert("CBL", "COBOL");
    m.insert("CPY", "COPYBOOK");
    m.insert("LMT", "LIMIT");
    m.insert("TX", "TRANSACTION");
    m.insert("TXN", "TRANSACTION");
    m.insert("DR", "DEBIT");
    m.insert("CR", "CREDIT");
    m.insert("OVRD", "OVERDRAFT");
    m.insert("AUTH", "AUTHORIZATION");
    m.insert("USR", "USER");
    m.insert("CUST", "CUSTOMER");
    m.insert("SYS", "SYSTEM");
    m
});

/// Look up synonym of an abbreviated term
pub fn get_synonym(word: &str) -> Option<&'static str> {
    SYNONYM_MAP.get(word.to_uppercase().as_str()).copied()
}

/// Helper to expand common abbreviations in a text descriptor
pub fn expand_abbreviations(text: &str) -> String {
    let mut words = Vec::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        if word.is_empty() {
            continue;
        }
        if let Some(syn) = get_synonym(word) {
            words.push(syn);
        } else {
            words.push(word);
        }
    }
    words.join("_").to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_synonyms() {
        assert_eq!(get_synonym("witdl"), Some("WITHDRAWAL"));
        assert_eq!(get_synonym("BAL"), Some("BALANCE"));
        assert_eq!(get_synonym("unknown"), None);

        assert_eq!(
            expand_abbreviations("atm-witdl-lmt"),
            "ATM_WITHDRAWAL_LIMIT"
        );
    }
}
