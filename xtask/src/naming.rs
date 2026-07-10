//! Case conversion + identifier sanitizing for scaffolded drafts.

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof", "unsafe",
    "unsized", "use", "virtual", "where", "while", "yield",
];

/// Split into words on non-alphanumerics and camelCase boundaries.
fn words(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut words = Vec::new();
    let mut cur = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if c.is_ascii_uppercase() && !cur.is_empty() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            // Boundary: aB / 1B, or the last capital of an acronym run (ABc).
            if prev.is_ascii_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_ascii_uppercase() && next_lower)
            {
                words.push(std::mem::take(&mut cur));
            }
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

pub fn pascal(s: &str) -> String {
    let mut out: String = words(s)
        .iter()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase(),
                None => String::new(),
            }
        })
        .collect();
    if out.is_empty() {
        out = "Unnamed".into();
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, 'N');
    }
    out
}

pub fn snake(s: &str) -> String {
    let mut out = words(s)
        .iter()
        .map(|w| w.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("_");
    if out.is_empty() {
        out = "unnamed".into();
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, 'n');
    }
    out
}

/// Sanitize a wire name into a Rust field ident.
/// Returns `(ident, needs_serde_rename)` — rename is needed whenever the ident
/// differs from the wire name (brackets, keywords, camelCase, …).
pub fn field(wire: &str) -> (String, bool) {
    let mut ident = snake(wire);
    if KEYWORDS.contains(&ident.as_str()) {
        ident.push('_');
    }
    let needs_rename = ident != wire;
    (ident, needs_rename)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(pascal("available_phone_numbers"), "AvailablePhoneNumbers");
        assert_eq!(pascal("10dlc_Error"), "N10dlcError");
        assert_eq!(pascal("FQDNConnection"), "FqdnConnection");
        assert_eq!(snake("Call Commands"), "call_commands");
        assert_eq!(snake("TeXML REST Commands"), "te_xml_rest_commands");
        assert_eq!(field("page[number]"), ("page_number".into(), true));
        assert_eq!(field("type"), ("type_".into(), true));
        assert_eq!(field("to"), ("to".into(), false));
    }
}
