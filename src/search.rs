//! `roz search`: find tagged files anywhere with Spotlight.

use crate::foundation::finder_order;
use crate::output::{print_error, print_line};
use crate::spotlight::{SpotlightError, spotlight_search};

/// `roz [-d <dir>] search <tag> [<tag> ...]`: asks Spotlight for every file and
/// folder on the computer (or, if `only_in_working_directory`, below the working
/// directory, as with `mdfind -onlyin`) that has every given tag, and prints
/// their full paths in Finder's order. Tags match without regard to case, as in Finder. Only what
/// Spotlight has indexed is found, as with `mdfind`. Returns the exit code.
pub fn run_search(tags: &[String], only_in_working_directory: bool) -> i32 {
    // [Step] Build the Spotlight query that asks for every tag
    let query = spotlight_query(tags);

    // [Step] With `-d`, search only below the working directory, which is the `-d` folder by now
    let scope = if only_in_working_directory {
        match std::env::current_dir() {
            Ok(directory) => Some(directory),
            Err(error) => {
                // [Case] If the working directory can't be read, report it and exit with an error
                print_error(&format!("search: {error}"));
                return 1;
            }
        }
    } else {
        // [Case] Without `-d`, search the whole computer
        None
    };

    // [Step] Run the search
    let mut paths = match spotlight_search(&query, scope.as_deref()) {
        Ok(paths) => paths,
        Err(SpotlightError::BadQuery) => {
            // [Case] If Spotlight can't make sense of the query, report it and exit with an error
            print_error(&format!(
                "search: Spotlight couldn't read the query {query}"
            ));
            return 1;
        }
        Err(SpotlightError::SearchFailed) => {
            // [Case] If the search can't run, as when Spotlight is turned off, report it and exit with an error
            print_error("search: Spotlight search failed (is Spotlight indexing turned on?)");
            return 1;
        }
    };

    // [Step] Print the paths in Finder's order, so the output is the same on every run
    paths.sort_by(|a, b| finder_order(a, b));
    for path in &paths {
        print_line(path);
    }
    0
}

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
