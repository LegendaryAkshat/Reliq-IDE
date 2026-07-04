use crate::cleaner;
use crate::synonyms;

/// Canonicalize an input label or identifier.
/// It splits terms by common delimiters, cleans each term, expands synonyms,
/// and re-joins them with underscores.
pub fn canonicalize(input: &str) -> String {
    let mut parts = Vec::new();
    // Split by hyphens, underscores, or spaces
    for part in input.split(['-', '_', ' ']) {
        if part.is_empty() {
            continue;
        }
        let cleaned = cleaner::clean(part);
        if cleaned.is_empty() {
            continue;
        }
        // Skip mainframe engine/filler words that don't add domain semantic value
        if cleaned == "CBL"
            || cleaned == "COBOL"
            || cleaned == "PGM"
            || cleaned == "PROGRAM"
            || cleaned == "COPY"
            || cleaned == "COPYBOOK"
            || cleaned == "T"
            || cleaned == "CPY"
        {
            continue;
        }
        if let Some(synonym) = synonyms::get_synonym(&cleaned) {
            parts.push(synonym.to_string());
        } else {
            parts.push(cleaned);
        }
    }

    if parts.is_empty() {
        // Fallback to simple cleaning if no delimiters found
        let cleaned = cleaner::clean(input);
        if let Some(synonym) = synonyms::get_synonym(&cleaned) {
            synonym.to_string()
        } else {
            cleaned
        }
    } else {
        parts.join("_")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canonicalize() {
        assert_eq!(canonicalize("ATM-WITDL-LMT"), "ATM_WITHDRAWAL_LIMIT");
        assert_eq!(canonicalize("cbl-dep-acct-pgm"), "DEPOSIT_ACCOUNT");
        assert_eq!(canonicalize("  atm_witdl  "), "ATM_WITHDRAWAL");
        assert_eq!(canonicalize("simple"), "SIMPLE");
    }
}
