//! Parses roz's command line by following the grammar in grammar.md, one
//! function per grammar rule. Each `parse_…` function consumes the arguments
//! its rule matches from the front of `arguments` and returns a `UsageError`
//! when they don't fit.

use std::fmt;

/// A usage error found while reading the command line. Roz prints it and exits with code 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    pub message: String,
}

impl UsageError {
    /// A usage error with `message`.
    pub fn new(message: impl Into<String>) -> Self {
        UsageError {
            message: message.into(),
        }
    }
}

impl fmt::Display for UsageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

/// The arguments not yet read: a slice that each `parse_…` function moves past what it consumes.
pub type Arguments<'a> = &'a [String];

/// A flag read by `parse_flag`: the name it was given as, and its value if it takes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    /// The flag's name as typed, without any `=value`, such as `-d` or `--dir`.
    pub name: String,

    /// The flag's value, or `None` for a flag that doesn't take one.
    pub value: Option<String>,
}

/// Reads one flag from the front of `arguments`, if it's one of `names`.
///
/// A flag that doesn't take a value is written alone (`-v`, `--verbose`). A flag
/// that takes a value is written `-a value`, `-a=value`, `--dir value` or
/// `--dir=value`. Returns `None` without consuming anything when the next
/// argument isn't one of `names`.
pub fn parse_flag(
    arguments: &mut Arguments,
    names: &[&str],
    takes_value: bool,
) -> Result<Option<Flag>, UsageError> {
    // [Case] If the next argument isn't one of these flags, leave it alone
    let Some((name, equals_value)) = arguments.first().and_then(|argument| split_flag(argument))
    else {
        return Ok(None);
    };
    if !names.contains(&name.as_str()) {
        return Ok(None);
    }

    // [Step] Consume the flag
    *arguments = &arguments[1..];

    // [Case] A flag without a value can't be given one with `=`
    if !takes_value {
        if equals_value.is_some() {
            return Err(UsageError::new(format!("{name}: doesn't take a value")));
        }
        return Ok(Some(Flag { name, value: None }));
    }

    // [Step] Take the value from after the `=`, or else from the next argument
    let value = match equals_value {
        Some(value) => Some(value),
        None => pop_first(arguments),
    };

    // [Case] A missing or empty value, as in `-d`, `-d=` or `-d ""`, is a usage error
    match value {
        Some(value) if !value.is_empty() => Ok(Some(Flag {
            name,
            value: Some(value),
        })),
        _ => Err(UsageError::new(format!("{name}: missing value"))),
    }
}

/// Removes and returns the first argument, or `None` when there are none left.
pub fn pop_first(arguments: &mut Arguments) -> Option<String> {
    // [Step] Take the first argument and move past it
    let (first, rest) = arguments.split_first()?;
    *arguments = rest;
    Some(first.clone())
}

/// Splits a flag into its name and `=value`, or returns `None` when the argument isn't a flag.
///
/// The name is a short flag (`-` and one letter, as in `-d`) or a long flag
/// (`--`, a letter, then letters, digits or dashes, as in `--dry-run`). The
/// value is everything after the first `=` (which may be empty or contain more
/// `=`s), or `None` when there's no `=`. `-`, `--`, `-dx`, `---x` and `--=x`
/// aren't flags.
pub fn split_flag(argument: &str) -> Option<(String, Option<String>)> {
    // [Step] Split at the first `=`, if there's one
    let (name, value) = match argument.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (argument, None),
    };

    // [Case] A value can't span lines, so an argument with a line break isn't a flag
    if value.is_some_and(|value| value.contains(['\n', '\r'])) {
        return None;
    }

    // [Case] If the name isn't a short or a long flag, the argument isn't a flag
    if !is_short_flag(name) && !is_long_flag(name) {
        return None;
    }

    Some((name.to_string(), value.map(str::to_string)))
}

/// Whether `name` is `-` and one letter, as in `-d`.
fn is_short_flag(name: &str) -> bool {
    // [Step] Take what follows the dash, and expect exactly one ASCII letter
    let mut rest = match name.strip_prefix('-') {
        Some(rest) => rest.chars(),
        // [Case] Without a dash, it's not a flag
        None => return false,
    };
    matches!((rest.next(), rest.next()), (Some(letter), None) if letter.is_ascii_alphabetic())
}

/// Whether `name` is `--`, a letter, then letters, digits or dashes, as in `--dry-run`.
fn is_long_flag(name: &str) -> bool {
    // [Step] Take what follows the two dashes
    let Some(rest) = name.strip_prefix("--") else {
        // [Case] Without two dashes, it's not a long flag
        return false;
    };

    // [Step] Expect a letter first, then only letters, digits or dashes
    let mut characters = rest.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Owned copies of `words`, as arguments arrive on the command line.
    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn split_flag_reads_short_and_long_flags_with_and_without_values() {
        // [Step] Expect each flag shape to split into its name and value
        let split = |argument: &str| split_flag(argument);
        assert_eq!(split("-d"), Some(("-d".into(), None)));
        assert_eq!(split("--dry-run"), Some(("--dry-run".into(), None)));
        assert_eq!(split("-d=x"), Some(("-d".into(), Some("x".into()))));
        assert_eq!(split("--dir="), Some(("--dir".into(), Some("".into()))));
        assert_eq!(
            split("--dir=a=b"),
            Some(("--dir".into(), Some("a=b".into())))
        );
    }

    #[test]
    fn split_flag_rejects_what_isnt_a_flag() {
        // [Step] Expect none of these to be read as a flag
        for argument in [
            "", "-", "--", "-dx", "---x", "--=x", "-1", "--1x", "word", "-d=a\nb",
        ] {
            assert_eq!(split_flag(argument), None, "argument: {argument:?}");
        }
    }

    #[test]
    fn parse_flag_consumes_only_a_named_flag() {
        // [Step] Expect a different flag or a word to be left alone
        let all = strings(&["-x", "word"]);
        let mut arguments: Arguments = &all;
        assert_eq!(parse_flag(&mut arguments, &["-d"], false), Ok(None));
        assert_eq!(arguments.len(), 2);

        // [Step] Expect a named flag to be consumed
        let all = strings(&["--all", "word"]);
        let mut arguments: Arguments = &all;
        let flag = parse_flag(&mut arguments, &["-a", "--all"], false).unwrap();
        assert_eq!(
            flag,
            Some(Flag {
                name: "--all".into(),
                value: None
            })
        );
        assert_eq!(arguments, ["word"]);
    }

    #[test]
    fn parse_flag_reads_a_value_in_every_spelling() {
        // [Step] Expect the value from after `=` or from the next argument
        for words in [&["-d", "x"][..], &["-d=x"], &["--dir", "x"], &["--dir=x"]] {
            let all = strings(words);
            let mut arguments: Arguments = &all;
            let flag = parse_flag(&mut arguments, &["-d", "--dir"], true)
                .unwrap()
                .unwrap();
            assert_eq!(flag.value.as_deref(), Some("x"), "words: {words:?}");
            assert!(arguments.is_empty());
        }
    }

    #[test]
    fn parse_flag_reports_a_bad_value() {
        // [Step] Expect a missing or empty value, or a value on a flag that takes none, to be an error
        let error = |words: &[&str], takes_value| {
            let all = strings(words);
            let mut arguments: Arguments = &all;
            parse_flag(&mut arguments, &["-d"], takes_value)
                .unwrap_err()
                .message
        };
        assert_eq!(error(&["-d"], true), "-d: missing value");
        assert_eq!(error(&["-d="], true), "-d: missing value");
        assert_eq!(error(&["-d", ""], true), "-d: missing value");
        assert_eq!(error(&["-d=x"], false), "-d: doesn't take a value");
    }
}
