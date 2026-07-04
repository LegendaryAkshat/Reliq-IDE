//! Strip hedging disclaimers from LLM answers.

use std::sync::LazyLock;

use regex::Regex;

static PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"For a more detailed understanding.+?would be necessary\.?",
        r"for a more detailed understanding.+?would be necessary\.?",
        r"[Tt]he complete source code of .+? would be necessary\.?",
        r"[Tt]he full source code.+? would be necessary\.?",
        r".+? would be necessary to (?:fully |better )?(?:understand|analyze|determine).+?\.?",
        r"[Tt]o fully understand.+?(?:source code|logic).+?\.?",
        r"[Ii] would need (?:access to |the )?(?:complete |full )?source.+?\.?",
        r"[Ww]ithout (?:the )?(?:complete |full )?source code.+?\.?",
        r"[Pp]lease provide (?:the )?(?:complete |full )?source.+?\.?",
        r"[Aa]ccess to the (?:complete |full )?(?:source|file).+?\.?",
        r"\b[A-Za-z0-9]+\.[A-Za-z]{1,8} would be necessary\.?",
    ]
    .iter()
    .filter_map(|p| Regex::new(&format!("(?is){p}")).ok())
    .collect()
});

pub fn sanitize_llm_answer(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let mut out = text.to_string();
    for pat in PATTERNS.iter() {
        out = pat.replace_all(&out, "").to_string();
    }
    out = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&out, "\n\n")
        .to_string();
    out = Regex::new(r"  +")
        .unwrap()
        .replace_all(&out, " ")
        .to_string();
    out.trim().to_string()
}
