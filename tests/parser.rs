//! Tests for the argument parser, which needs no files.

use roz::args::{Command, Invocation, UsageError, parse_arguments};

/// Parses `words` as the arguments after `roz`.
fn parse(words: &[&str]) -> Result<Invocation, UsageError> {
    let arguments: Vec<String> = words.iter().map(|word| word.to_string()).collect();
    parse_arguments(&arguments)
}

/// Parses `words` and returns just the command, failing the test on a usage error.
fn command(words: &[&str]) -> Command {
    parse(words).unwrap().command
}

/// The message of the usage error that parsing `words` gives, or `None` if it parses.
fn usage_error(words: &[&str]) -> Option<String> {
    parse(words).err().map(|error| error.message)
}

/// The tags of an `ls` command, failing the test for any other command.
fn list_tags(command: Command) -> Vec<String> {
    match command {
        // [Case] An `ls` command: hand back its tags
        Command::List { tags, .. } => tags,
        // [Case] Anything else fails the test
        other => panic!("expected ls, got {other:?}"),
    }
}

// ls

#[test]
fn no_arguments_lists_everything() {
    // [Step] Parse an empty command line, and expect `ls` with no tags
    assert!(list_tags(command(&[])).is_empty());
}

#[test]
fn bare_tags_are_shorthand_for_ls() {
    // [Step] Expect `ls` with every argument but the keyword as a tag
    for words in [
        &["work"][..],
        &["work", "urgent"],
        &["ls", "work", "urgent"],
    ] {
        let expected: Vec<&str> = words.iter().copied().filter(|word| *word != "ls").collect();
        assert_eq!(list_tags(command(words)), expected, "words: {words:?}");
    }
}

#[test]
fn ls_lets_a_command_keyword_be_a_tag() {
    // [Step] Expect `ls <keyword>` to read the keyword as a tag
    for keyword in [
        "set", "rm", "tags", "clear", "find", "help", "version", "ls",
    ] {
        assert_eq!(list_tags(command(&["ls", keyword])), [keyword]);
    }
}

#[test]
fn ls_rejects_options_and_empty_tags() {
    // [Step] Expect an unknown option and an empty tag to be usage errors
    assert_eq!(usage_error(&["-x"]).as_deref(), Some("-x: unknown option"));
    assert_eq!(
        usage_error(&["ls", "--verbose"]).as_deref(),
        Some("--verbose: unknown option")
    );
    assert_eq!(usage_error(&["ls", ""]).as_deref(), Some("empty argument"));
    assert_eq!(usage_error(&["-s"]).as_deref(), Some("-s: unknown option"));
}

// help and version

#[test]
fn help_can_be_given_in_every_spelling() {
    for name in ["help", "-h", "--help"] {
        // [Step] Parse the name alone, and expect help
        assert_eq!(command(&[name]), Command::Help);

        // [Step] Expect anything after it to be a usage error
        assert_eq!(
            usage_error(&[name, "x"]),
            Some(format!("{name}: takes no arguments"))
        );
    }
}

#[test]
fn version_can_be_given_in_every_spelling() {
    for name in ["version", "--version"] {
        // [Step] Parse the name alone, and expect version
        assert_eq!(command(&[name]), Command::Version);

        // [Step] Expect anything after it to be a usage error
        assert_eq!(
            usage_error(&[name, "x"]),
            Some(format!("{name}: takes no arguments"))
        );
    }
}
