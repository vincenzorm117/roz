//! `roz search`: find tagged files anywhere with Spotlight.

/// The Spotlight query that matches an item with every one of `tags`, ignoring
/// case, such as `kMDItemUserTags == "work"c && kMDItemUserTags == "urgent"c`.
pub fn spotlight_query(tags: &[String]) -> String {
    // [Step] Make one case-insensitive clause per tag, and require all of them
    tags.iter()
        .map(|tag| format!("kMDItemUserTags == \"{}\"c", escape_for_spotlight(tag)))
        .collect::<Vec<_>>()
        .join(" && ")
}

/// `value` escaped for a double-quoted Spotlight query string: `\`, `"` and the
/// `*` wildcard get a `\` in front, so a tag is matched exactly as written.
pub fn escape_for_spotlight(value: &str) -> String {
    // [Step] Put a backslash before each character Spotlight would otherwise read as syntax
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        // [Case] A backslash, quote or wildcard is escaped
        if matches!(character, '\\' | '"' | '*') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotlight_query_asks_for_every_tag_ignoring_case() {
        // [Step] Expect one clause per tag, each case-insensitive, joined with &&
        assert_eq!(
            spotlight_query(&["work".into()]),
            r#"kMDItemUserTags == "work"c"#
        );
        assert_eq!(
            spotlight_query(&["work".into(), "Needs review".into()]),
            r#"kMDItemUserTags == "work"c && kMDItemUserTags == "Needs review"c"#
        );
    }

    #[test]
    fn escape_for_spotlight_escapes_backslashes_quotes_and_wildcards() {
        // [Step] Expect the query syntax characters to be escaped, and everything else left alone
        assert_eq!(escape_for_spotlight(r#"a\b"c*d?e'f"#), r#"a\\b\"c\*d?e'f"#);
        assert_eq!(escape_for_spotlight("Café"), "Café");
    }
}
