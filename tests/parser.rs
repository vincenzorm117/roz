//! Tests for the argument parser, which needs no files.

use roz::args::{
    Command, FindOptions, Invocation, ListOptions, SearchOrder, UsageError, parse_arguments,
};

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

/// The options of an `ls` command, failing the test for any other command.
fn list_options(command: Command) -> ListOptions {
    match command {
        // [Case] An `ls` command: hand back its options
        Command::List { options, .. } => options,
        // [Case] Anything else fails the test
        other => panic!("expected ls, got {other:?}"),
    }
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
        "set", "rm", "tags", "clear", "find", "search", "help", "version", "ls",
    ] {
        assert_eq!(list_tags(command(&["ls", keyword])), [keyword]);
    }
}

#[test]
fn ls_hides_tags_by_default_and_the_last_tags_flag_wins() {
    let cases: [(&[&str], bool); 7] = [
        (&[], false),
        (&["-t"], true),
        (&["--tags"], true),
        (&["-T"], false),
        (&["--no-tags"], false),
        (&["-t", "-T"], false),
        (&["-T", "--tags"], true),
    ];
    for (flags, expected) in cases {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for prefix in [&[][..], &["ls"]] {
            let words = [prefix, flags, &["work"]].concat();
            assert_eq!(list_tags(command(&words)), ["work"], "words: {words:?}");
            assert_eq!(
                list_options(command(&words)).show_tags,
                expected,
                "words: {words:?}"
            );
        }
    }
}

/// Checks that each of `cases`' flags, with and without the `ls` keyword and
/// followed by a tag, gives the expected value of the option `field` reads.
fn check_list_flag(cases: &[(&[&str], bool)], field: fn(&ListOptions) -> bool) {
    for (flags, expected) in cases {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for prefix in [&[][..], &["ls"]] {
            let words = [prefix, flags, &["work"]].concat();
            assert_eq!(list_tags(command(&words)), ["work"], "words: {words:?}");
            assert_eq!(
                field(&list_options(command(&words))),
                *expected,
                "words: {words:?}"
            );
        }
    }
}

#[test]
fn ls_all_includes_hidden_entries_in_either_spelling() {
    check_list_flag(
        &[
            (&[], false),
            (&["-a"], true),
            (&["--all"], true),
            (&["-t", "-a", "-T"], true),
        ],
        |options| options.all,
    );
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
    assert_eq!(
        usage_error(&["work", "-t"]).as_deref(),
        Some("ls: -t must come before the tags (try 'roz ls -t <tag>')")
    );
    assert_eq!(
        usage_error(&["ls", "work", "--no-tags"]).as_deref(),
        Some("ls: --no-tags must come before the tags (try 'roz ls --no-tags <tag>')")
    );
    assert_eq!(
        usage_error(&["-t=x"]).as_deref(),
        Some("-t: doesn't take a value")
    );
    assert_eq!(
        usage_error(&["work", "--all"]).as_deref(),
        Some("ls: --all must come before the tags (try 'roz ls --all <tag>')")
    );
    assert_eq!(
        usage_error(&["-a=x"]).as_deref(),
        Some("-a: doesn't take a value")
    );
    assert_eq!(
        usage_error(&["work", "-d", "x"]).as_deref(),
        Some("-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    );
}

// -d / --dir

#[test]
fn no_arguments_gives_no_directory() {
    // [Step] Expect no `-d` when none was given
    assert_eq!(parse(&[]).unwrap().directory, None);
}

#[test]
fn directory_takes_its_value_in_every_spelling() {
    for words in [
        &["-d", "docs"][..],
        &["-d=docs"],
        &["--dir", "docs"],
        &["--dir=docs"],
    ] {
        // [Step] Parse, and expect the directory to be read
        let mut all = words.to_vec();
        all.push("work");
        let invocation = parse(&all).unwrap();
        assert_eq!(
            invocation.directory.as_deref(),
            Some("docs"),
            "words: {words:?}"
        );

        // [Step] Expect the rest to still be read as the command
        assert_eq!(list_tags(invocation.command), ["work"]);
    }
}

#[test]
fn directory_keeps_everything_after_the_first_equals() {
    assert_eq!(
        parse(&["--dir=a=b"]).unwrap().directory.as_deref(),
        Some("a=b")
    );
}

#[test]
fn directory_needs_a_value_that_doesnt_start_with_a_dash() {
    // [Step] Expect a missing, empty or dash-led directory to be a usage error
    assert_eq!(usage_error(&["-d"]).as_deref(), Some("-d: missing value"));
    assert_eq!(usage_error(&["-d="]).as_deref(), Some("-d: missing value"));
    assert_eq!(
        usage_error(&["--dir", ""]).as_deref(),
        Some("--dir: missing value")
    );
    assert_eq!(
        usage_error(&["-d", "-x"]).as_deref(),
        Some("-d: directory can't start with '-' (try 'roz -d ./-x')")
    );
    assert_eq!(
        usage_error(&["--dir=-x"]).as_deref(),
        Some("--dir: directory can't start with '-' (try 'roz --dir ./-x')")
    );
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

#[test]
fn help_and_version_accept_a_directory_before_them() {
    // [Step] Expect `-d` to be read and the command still recognized
    let invocation = parse(&["-d", "docs", "--version"]).unwrap();
    assert_eq!(invocation.directory.as_deref(), Some("docs"));
    assert_eq!(invocation.command, Command::Version);
}

#[test]
fn ls_slash_adds_slashes_in_either_spelling() {
    check_list_flag(
        &[
            (&[], false),
            (&["-p"], true),
            (&["--slash"], true),
            (&["-a", "-p", "-t"], true),
        ],
        |options| options.slash,
    );
}

#[test]
fn ls_slash_must_come_before_the_tags() {
    assert_eq!(
        usage_error(&["work", "-p"]).as_deref(),
        Some("ls: -p must come before the tags (try 'roz ls -p <tag>')")
    );
}

#[test]
fn ls_reverse_reverses_in_either_spelling() {
    check_list_flag(
        &[
            (&[], false),
            (&["-r"], true),
            (&["--reverse"], true),
            (&["-p", "-r", "-T"], true),
        ],
        |options| options.reverse,
    );
}

#[test]
fn ls_reverse_must_come_before_the_tags() {
    assert_eq!(
        usage_error(&["work", "--reverse"]).as_deref(),
        Some("ls: --reverse must come before the tags (try 'roz ls --reverse <tag>')")
    );
}

#[test]
fn ls_size_sorts_by_size_in_either_spelling() {
    check_list_flag(
        &[
            (&[], false),
            (&["-S"], true),
            (&["--size"], true),
            (&["-r", "-S", "-t"], true),
        ],
        |options| options.by_size,
    );
}

#[test]
fn ls_size_must_come_before_the_tags() {
    assert_eq!(
        usage_error(&["work", "-S"]).as_deref(),
        Some("ls: -S must come before the tags (try 'roz ls -S <tag>')")
    );
}

// tags

#[test]
fn tags_takes_no_arguments() {
    // [Step] Expect `tags` alone to parse
    assert_eq!(command(&["tags"]), Command::Tags);

    // [Step] Expect an extra word or option to be a usage error
    assert_eq!(
        usage_error(&["tags", "work"]).as_deref(),
        Some("tags: takes no arguments (to list entries tagged 'tags', use 'roz ls tags')")
    );
    assert_eq!(
        usage_error(&["tags", "-x"]).as_deref(),
        Some("-x: unknown option")
    );
    assert_eq!(
        usage_error(&["tags", "-d", "x"]).as_deref(),
        Some("-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    );
}

// search

#[test]
fn search_reads_every_argument_as_a_tag() {
    let cases: [&[&str]; 2] = [&["work"], &["work", "Needs review"]];
    for tags in cases {
        // [Step] Parse `search` with the tags, and expect them back in order
        let words = [&["search"], tags].concat();
        match command(&words) {
            // [Case] A `search` command: check its tags
            Command::Search { tags: parsed } => assert_eq!(parsed, tags),
            // [Case] Anything else fails the test
            other => panic!("expected search, got {other:?}"),
        }
    }
}

#[test]
fn search_needs_a_tag_and_takes_no_options() {
    // [Step] Expect no tags, an option, and an empty tag to be usage errors
    assert_eq!(
        usage_error(&["search"]).as_deref(),
        Some("search: no tags given (usage: roz search <tag> [<tag> ...])")
    );
    assert_eq!(
        usage_error(&["search", "-t", "work"]).as_deref(),
        Some("-t: unknown option")
    );
    assert_eq!(
        usage_error(&["search", "work", "-a"]).as_deref(),
        Some("-a: unknown option")
    );
    assert_eq!(
        usage_error(&["search", ""]).as_deref(),
        Some("empty argument")
    );
}

// set and rm

#[test]
fn set_reads_files_before_the_separator_and_tags_after_it() {
    // [Step] Parse `set`, and expect the tag starting with - to be read as a tag
    assert_eq!(
        command(&["set", "a.txt", "b.txt", "--", "work", "-odd"]),
        Command::Set {
            files: vec!["a.txt".into(), "b.txt".into()],
            tags: vec!["work".into(), "-odd".into()],
        }
    );
}

/// Checks that `name` (`set` or `rm`) needs files, a `--`, and tags.
fn check_files_then_tags_errors(name: &str) {
    // [Step] Expect each missing piece, an option as a file, and an empty tag to be usage errors
    let usage = format!("usage: roz {name} <file> [<file> ...] -- <tag> [<tag> ...]");
    let no_files = format!("{name}: no files given ({usage})");
    assert_eq!(usage_error(&[name]), Some(no_files.clone()));
    assert_eq!(usage_error(&[name, "--", "work"]), Some(no_files));
    assert_eq!(
        usage_error(&[name, "a.txt"]),
        Some(format!(
            "{name}: missing '--' between files and tags (try 'roz {name} a.txt -- <tag>')"
        ))
    );
    assert_eq!(
        usage_error(&[name, "a.txt", "--"]),
        Some(format!("{name}: no tags given ({usage})"))
    );
    assert_eq!(
        usage_error(&[name, "-notes.txt", "--", "work"]).as_deref(),
        Some("-notes.txt: unknown option")
    );
    assert_eq!(
        usage_error(&[name, "a.txt", "--", ""]).as_deref(),
        Some("empty argument")
    );
}

#[test]
fn set_needs_files_a_separator_and_tags() {
    check_files_then_tags_errors("set");
}

#[test]
fn rm_reads_files_before_the_separator_and_tags_after_it() {
    // [Step] Parse `rm`, and expect a second -- to be read as a tag
    assert_eq!(
        command(&["rm", "a.txt", "--", "work", "--", "urgent"]),
        Command::Remove {
            files: vec!["a.txt".into()],
            tags: vec!["work".into(), "--".into(), "urgent".into()],
        }
    );
}

#[test]
fn rm_needs_files_a_separator_and_tags() {
    check_files_then_tags_errors("rm");
}

// clear

#[test]
fn clear_reads_every_argument_as_a_file_even_one_starting_with_a_dash() {
    // [Step] Expect every argument to be a file
    assert_eq!(
        command(&["clear", "a.txt", "-b.txt", "--"]),
        Command::Clear {
            files: vec!["a.txt".into(), "-b.txt".into(), "--".into()],
        }
    );

    // [Step] Expect no files, or an empty one, to be a usage error
    assert_eq!(
        usage_error(&["clear"]).as_deref(),
        Some("clear: no files given (usage: roz clear <file> [<file> ...])")
    );
    assert_eq!(
        usage_error(&["clear", ""]).as_deref(),
        Some("empty argument")
    );
}

// find

/// The tags and options of a `find` command, failing the test for any other command.
fn find_parts(command: Command) -> (Vec<String>, FindOptions) {
    match command {
        // [Case] A `find` command: hand back its tags and options
        Command::Find { tags, options } => (tags, options),
        // [Case] Anything else fails the test
        other => panic!("expected find, got {other:?}"),
    }
}

#[test]
fn find_searches_breadth_first_by_default() {
    // [Step] Parse `find` with two tags, and expect both tags and the breadth-first order
    let (tags, options) = find_parts(command(&["find", "work", "urgent"]));
    assert_eq!(tags, ["work", "urgent"]);
    assert_eq!(options.order, SearchOrder::BreadthFirst);
}

#[test]
fn find_takes_no_tags_with_or_without_an_order_flag() {
    for flags in [&[][..], &["-b"], &["-d"]] {
        // [Step] Parse `find` with no tags, and expect an empty tag list
        let words = [&["find"][..], flags].concat();
        assert!(find_parts(command(&words)).0.is_empty(), "flags: {flags:?}");
    }
}

#[test]
fn find_order_flags_pick_the_order_and_the_last_one_wins() {
    use SearchOrder::{BreadthFirst, DepthFirst};
    let cases: [(&[&str], SearchOrder); 7] = [
        (&["-b"], BreadthFirst),
        (&["--breadth"], BreadthFirst),
        (&["-d"], DepthFirst),
        (&["--depth"], DepthFirst),
        (&["-b", "-d"], DepthFirst),
        (&["-d", "-b"], BreadthFirst),
        (&["--depth", "--breadth", "-d"], DepthFirst),
    ];
    for (flags, expected) in cases {
        // [Step] Parse the flags followed by a tag, and expect the chosen order
        let words = [&["find"][..], flags, &["work"]].concat();
        let (tags, options) = find_parts(command(&words));
        assert_eq!(tags, ["work"]);
        assert_eq!(options.order, expected, "flags: {flags:?}");
    }
}

#[test]
fn find_reports_misplaced_order_flags_and_bad_options() {
    // [Step] Expect each malformed find command to give its own usage error
    let cases = [
        (
            &["find", "work", "-b"][..],
            "find: -b must come before the tags (try 'roz find -b <tag>')",
        ),
        (
            &["find", "work", "--depth"],
            "find: --depth must come before the tags (try 'roz find --depth <tag>')",
        ),
        (&["find", "-b=x", "work"], "-b: doesn't take a value"),
        (
            &["find", "--dir", "x", "work"],
            "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')",
        ),
        (&["find", "-x"], "-x: unknown option"),
        (&["find", ""], "empty argument"),
    ];
    for (words, expected) in cases {
        assert_eq!(
            usage_error(words).as_deref(),
            Some(expected),
            "words: {words:?}"
        );
    }
}

#[test]
fn find_rejects_unknown_options() {
    assert_eq!(
        usage_error(&["find", "-r"]).as_deref(),
        Some("-r: unknown option")
    );
}

#[test]
fn directory_before_find_is_still_the_directory() {
    // [Step] Expect the first `-d` to be the directory and the second to be depth-first
    let invocation = parse(&["-d", "src", "find", "-d", "work"]).unwrap();
    assert_eq!(invocation.directory.as_deref(), Some("src"));
    let (tags, options) = find_parts(invocation.command);
    assert_eq!(tags, ["work"]);
    assert_eq!(options.order, SearchOrder::DepthFirst);
}

#[test]
fn find_hides_tags_by_default_and_its_tags_flags_mix_with_the_order_flags() {
    use SearchOrder::{BreadthFirst, DepthFirst};
    let cases: [(&[&str], bool, SearchOrder); 6] = [
        (&[], false, BreadthFirst),
        (&["-t"], true, BreadthFirst),
        (&["--tags", "-d"], true, DepthFirst),
        (&["-d", "-T"], false, DepthFirst),
        (&["-t", "-b", "--no-tags"], false, BreadthFirst),
        (&["-T", "-d", "-t"], true, DepthFirst),
    ];
    for (flags, expected, expected_order) in cases {
        // [Step] Parse the flags followed by a tag, and expect the chosen setting and order
        let words = [&["find"][..], flags, &["work"]].concat();
        let (tags, options) = find_parts(command(&words));
        assert_eq!(tags, ["work"]);
        assert_eq!(options.show_tags, expected, "flags: {flags:?}");
        assert_eq!(options.order, expected_order, "flags: {flags:?}");
    }
}

#[test]
fn find_tags_flags_must_come_before_the_tags() {
    assert_eq!(
        usage_error(&["find", "work", "-t"]).as_deref(),
        Some("find: -t must come before the tags (try 'roz find -t <tag>')")
    );
}

/// Checks that each of `cases`' flags, after `find` and followed by a tag,
/// gives the expected value of the option `field` reads.
fn check_find_flag(cases: &[(&[&str], bool)], field: fn(&FindOptions) -> bool) {
    for (flags, expected) in cases {
        // [Step] Parse the flags followed by a tag, and expect the tag and the chosen setting
        let words = [&["find"][..], flags, &["work"]].concat();
        let (tags, options) = find_parts(command(&words));
        assert_eq!(tags, ["work"]);
        assert_eq!(field(&options), *expected, "flags: {flags:?}");
    }
}

#[test]
fn find_all_includes_hidden_entries_in_either_spelling() {
    check_find_flag(
        &[
            (&[], false),
            (&["-a"], true),
            (&["--all"], true),
            (&["-d", "-a", "-t"], true),
        ],
        |options| options.all,
    );
    assert_eq!(
        usage_error(&["find", "work", "-a"]).as_deref(),
        Some("find: -a must come before the tags (try 'roz find -a <tag>')")
    );
}

#[test]
fn find_slash_adds_slashes_in_either_spelling() {
    check_find_flag(
        &[
            (&[], false),
            (&["-p"], true),
            (&["--slash"], true),
            (&["-d", "-p", "-a"], true),
        ],
        |options| options.slash,
    );
    assert_eq!(
        usage_error(&["find", "work", "--slash"]).as_deref(),
        Some("find: --slash must come before the tags (try 'roz find --slash <tag>')")
    );
}

#[test]
fn find_size_sorts_by_size_in_either_spelling() {
    check_find_flag(
        &[
            (&[], false),
            (&["-S"], true),
            (&["--size"], true),
            (&["-d", "-S", "-p"], true),
        ],
        |options| options.by_size,
    );
    assert_eq!(
        usage_error(&["find", "work", "-S"]).as_deref(),
        Some("find: -S must come before the tags (try 'roz find -S <tag>')")
    );
}
