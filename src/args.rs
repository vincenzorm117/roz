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

/// A fully parsed command line: the `invocation` rule. Parsed once in
/// `main.rs` and passed whole to the functions that need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// The `-d`/`--dir` value exactly as typed, or `None` when no `-d` was
    /// given and Roz works in the directory it was run from.
    pub directory: Option<String>,

    /// The command to run. Without `ls`, this is the `roz [<tag> ...]` shorthand for `ls`.
    pub command: Command,
}

/// The `command` rule: what Roz was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `ls [<option> ...] [<tag> ...]`, or the `roz [<option> ...] [<tag> ...]`
    /// shorthand: list the entries that have every tag, as `options` say.
    List {
        tags: Vec<String>,
        options: ListOptions,
    },

    /// `set <file> [<file> ...] -- <tag> [<tag> ...]`: add the tags to the files.
    Set {
        tags: Vec<String>,
        files: Vec<String>,
    },

    /// `rm <file> [<file> ...] -- <tag> [<tag> ...]`: remove the tags from the files.
    Remove {
        tags: Vec<String>,
        files: Vec<String>,
    },

    /// `tags`: list every tag in use, with counts.
    Tags,

    /// `clear <file> [<file> ...]`: remove every tag from the files.
    Clear { files: Vec<String> },

    /// `find [<option> ...] [<tag> ...]`: search the whole tree for entries with
    /// every tag, or list every entry, as `options` say.
    Find {
        tags: Vec<String>,
        options: FindOptions,
    },

    /// `search <tag> [<tag> ...]`: ask Spotlight for every file on the computer
    /// (or in the `-d` folder) with every tag.
    Search { tags: Vec<String> },

    /// `help`, `-h` or `--help`: show the help text.
    Help,

    /// `version` or `--version`: show the version number.
    Version,
}

/// How `roz ls` lists entries, as set by its flags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListOptions {
    /// `-t`/`--tags`: show each entry's tags after its name. Off by default, or with `-T`/`--no-tags`.
    pub show_tags: bool,

    /// `-a`/`--all`: include hidden entries.
    pub all: bool,

    /// `-p`/`--slash`: add `/` after each folder's name.
    pub slash: bool,

    /// `-r`/`--reverse`: list in reverse order.
    pub reverse: bool,

    /// `-S`/`--size`: sort by size, largest first, instead of by name.
    pub by_size: bool,
}

/// How `roz find` searches and prints, as set by its flags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindOptions {
    /// `-b`/`--breadth` (the default) or `-d`/`--depth`: the order to walk the tree in.
    pub order: SearchOrder,

    /// `-t`/`--tags`: show each match's tags after its path. Off by default, or with `-T`/`--no-tags`.
    pub show_tags: bool,

    /// `-a`/`--all`: include hidden entries, and search inside hidden folders.
    pub all: bool,

    /// `-p`/`--slash`: add `/` after each folder's path.
    pub slash: bool,

    /// `-S`/`--size`: print the matches sorted by size, largest first, once the search is done.
    pub by_size: bool,
}

/// The order `roz find` walks the tree in. Both find the same entries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SearchOrder {
    /// `-b`/`--breadth`, the default: every entry one level down, then two levels down, and so on.
    #[default]
    BreadthFirst,

    /// `-d`/`--depth`: a folder, then everything inside it, then its next sibling.
    DepthFirst,
}

/// `invocation = "roz" , [ dir-option ] , [ command ] ;`
///
/// The entry point: parses everything after the program name.
pub fn parse_arguments(all: &[String]) -> Result<Invocation, UsageError> {
    let mut arguments: Arguments = all;

    // [Step] Read the optional `-d`/`--dir`, which can only come first
    let directory = parse_directory(&mut arguments)?;

    // [Step] Read the optional command from what's left
    let command = parse_command(&mut arguments)?;

    Ok(Invocation { directory, command })
}

/// The names the `-d`/`--dir` flag can be given as.
const DIRECTORY_FLAG_NAMES: &[&str] = &["-d", "--dir"];

/// `dir-option = ( "-d" | "--dir" ) , directory | "-d=" directory | "--dir=" directory ;`
///
/// Returns the directory, or `None` without consuming anything when the next
/// argument isn't `-d`/`--dir`.
pub fn parse_directory(arguments: &mut Arguments) -> Result<Option<String>, UsageError> {
    // [Case] If the next argument isn't `-d`/`--dir`, leave it for the command
    let Some(Flag {
        name,
        value: Some(directory),
    }) = parse_flag(arguments, DIRECTORY_FLAG_NAMES, true)?
    else {
        return Ok(None);
    };

    // [Case] A directory can't start with `-`; suggest `./` to reach one whose name does
    if directory.starts_with('-') {
        return Err(UsageError::new(format!(
            "{name}: directory can't start with '-' (try 'roz {name} ./{directory}')"
        )));
    }

    Ok(Some(directory))
}

/// `command = help-command | version-command | find-command | search-command | set-command | rm-command | tags-command | clear-command | list-command ;`
pub fn parse_command(arguments: &mut Arguments) -> Result<Command, UsageError> {
    // [Case] `help`, `-h` or `--help` asks for the help text
    if arguments
        .first()
        .is_some_and(|first| HELP_NAMES.contains(&first.as_str()))
    {
        parse_alone(arguments)?;
        return Ok(Command::Help);
    }

    // [Case] `version` or `--version` asks for the version number
    if arguments
        .first()
        .is_some_and(|first| VERSION_NAMES.contains(&first.as_str()))
    {
        parse_alone(arguments)?;
        return Ok(Command::Version);
    }

    // [Case] `find` starts a find command
    if arguments.first().is_some_and(|first| first == "find") {
        return parse_find(arguments);
    }

    // [Case] `search` starts a search command
    if arguments.first().is_some_and(|first| first == "search") {
        return parse_search(arguments);
    }

    // [Case] `set` starts a set command
    if arguments.first().is_some_and(|first| first == "set") {
        return parse_set(arguments);
    }

    // [Case] `rm` starts an rm command
    if arguments.first().is_some_and(|first| first == "rm") {
        return parse_remove(arguments);
    }

    // [Case] `tags` starts a tags command
    if arguments.first().is_some_and(|first| first == "tags") {
        return parse_tags_command(arguments);
    }

    // [Case] `clear` starts a clear command
    if arguments.first().is_some_and(|first| first == "clear") {
        return parse_clear(arguments);
    }

    // [Case] Anything else is `ls`, which can be written without the keyword
    parse_list(arguments)
}

/// The names `help-command` can be given as.
const HELP_NAMES: &[&str] = &["help", "-h", "--help"];

/// The names `version-command` can be given as.
const VERSION_NAMES: &[&str] = &["version", "--version"];

/// `help-command = "help" | "-h" | "--help" ;` and `version-command = "version" | "--version" ;`
///
/// Consumes the keyword, which must be the last argument. To filter by a tag
/// named `help` or `version`, use `roz ls help` or `roz ls version`.
pub fn parse_alone(arguments: &mut Arguments) -> Result<(), UsageError> {
    // [Step] Consume the keyword
    let keyword = pop_first(arguments).unwrap_or_default();

    // [Case] If anything follows, it's a usage error
    if !arguments.is_empty() {
        return Err(UsageError::new(format!("{keyword}: takes no arguments")));
    }

    Ok(())
}

/// The names of `find`'s breadth-first and depth-first flags.
const BREADTH_FLAG_NAMES: &[&str] = &["-b", "--breadth"];
const DEPTH_FLAG_NAMES: &[&str] = &["-d", "--depth"];

/// Every flag `find` takes, so one after a tag can be reported as out of place.
fn find_flag_names() -> Vec<&'static str> {
    [
        BREADTH_FLAG_NAMES,
        DEPTH_FLAG_NAMES,
        TAGS_FLAG_NAMES,
        NO_TAGS_FLAG_NAMES,
        ALL_FLAG_NAMES,
        SLASH_FLAG_NAMES,
        SIZE_FLAG_NAMES,
    ]
    .concat()
}

/// `find-command = "find" , { find-option } , { tag } ;`
/// `find-option = order-option | tags-option | "-a" | "--all" | "-p" | "--slash" | "-S" | "--size" ;`
/// `order-option = "-b" | "--breadth" | "-d" | "--depth" ;`
///
/// With no tags, every entry matches. The search is breadth-first and tags
/// are hidden unless a flag says otherwise, and hidden entries are skipped.
/// The flags come before the tags, in any order, and the last of each kind wins. After `find`, `-d` means `--depth`;
/// `--dir` is still an error. To filter by a tag named `find`, use `roz ls find`.
pub fn parse_find(arguments: &mut Arguments) -> Result<Command, UsageError> {
    // [Step] Consume the `find` keyword
    *arguments = &arguments[1..];
    let mut options = FindOptions::default();

    // [Step] Read flags until something else comes up, letting the last of each kind win
    loop {
        if parse_flag(arguments, BREADTH_FLAG_NAMES, false)?.is_some() {
            // [Case] `-b`/`--breadth`: search breadth-first
            options.order = SearchOrder::BreadthFirst;
        } else if parse_flag(arguments, DEPTH_FLAG_NAMES, false)?.is_some() {
            // [Case] `-d`/`--depth`: search depth-first
            options.order = SearchOrder::DepthFirst;
        } else if let Some(show_tags) = parse_tags_flag(arguments)? {
            // [Case] `-t`/`--tags` or `-T`/`--no-tags`: show or hide each match's tags
            options.show_tags = show_tags;
        } else if parse_flag(arguments, ALL_FLAG_NAMES, false)?.is_some() {
            // [Case] `-a`/`--all`: include hidden entries and search hidden folders
            options.all = true;
        } else if parse_flag(arguments, SLASH_FLAG_NAMES, false)?.is_some() {
            // [Case] `-p`/`--slash`: add `/` after folder paths
            options.slash = true;
        } else if parse_flag(arguments, SIZE_FLAG_NAMES, false)?.is_some() {
            // [Case] `-S`/`--size`: sort the matches by size
            options.by_size = true;
        } else {
            // [Case] Anything else starts the tags
            break;
        }
    }

    // [Step] Read every remaining argument as a tag, rejecting find's flags there
    let tags = parse_tags(arguments, "find", &find_flag_names())?;

    Ok(Command::Find { tags, options })
}

/// `search-command = "search" , tag , { tag } ;`
///
/// `search` takes no options, and needs at least one tag. To filter by a tag
/// named `search`, use `roz ls search`.
pub fn parse_search(arguments: &mut Arguments) -> Result<Command, UsageError> {
    // [Step] Consume the `search` keyword
    *arguments = &arguments[1..];

    // [Step] Read every remaining argument as a tag
    let tags = parse_tags(arguments, "search", &[])?;

    // [Case] At least one tag is required, so the whole computer isn't listed
    if tags.is_empty() {
        return Err(UsageError::new(
            "search: no tags given (usage: roz search <tag> [<tag> ...])",
        ));
    }

    Ok(Command::Search { tags })
}

/// `set-command = "set" , file-word , { file-word } , "--" , tag-arg , { tag-arg } ;`
///
/// To filter by a tag named `set`, use `roz ls set`.
pub fn parse_set(arguments: &mut Arguments) -> Result<Command, UsageError> {
    let (files, tags) = parse_files_then_tags(arguments, "set")?;
    Ok(Command::Set { tags, files })
}

/// `rm-command = "rm" , file-word , { file-word } , "--" , tag-arg , { tag-arg } ;`
///
/// To filter by a tag named `rm`, use `roz ls rm`.
pub fn parse_remove(arguments: &mut Arguments) -> Result<Command, UsageError> {
    let (files, tags) = parse_files_then_tags(arguments, "rm")?;
    Ok(Command::Remove { tags, files })
}

/// `command , file-word , { file-word } , "--" , tag-arg , { tag-arg }`: the
/// shape shared by `set` and `rm`. Files come before `--` and tags after it. A file before
/// `--` can't start with `-`, since that would be an option (`./-notes.txt`
/// reaches one that does). A tag after `--` can.
pub fn parse_files_then_tags(
    arguments: &mut Arguments,
    command: &str,
) -> Result<(Vec<String>, Vec<String>), UsageError> {
    // [Step] Consume the command keyword
    *arguments = &arguments[1..];
    let usage = format!("usage: roz {command} <file> [<file> ...] -- <tag> [<tag> ...]");

    // [Step] Read files up to the `--` separator
    let mut files = Vec::new();
    while arguments.first().is_some_and(|next| next != "--") {
        files.push(parse_word(arguments)?);
    }

    // [Case] At least one file is required
    if files.is_empty() {
        return Err(UsageError::new(format!(
            "{command}: no files given ({usage})"
        )));
    }

    // [Case] The `--` separator is required, so a tag is never mistaken for a file
    if pop_first(arguments).as_deref() != Some("--") {
        return Err(UsageError::new(format!(
            "{command}: missing '--' between files and tags (try 'roz {command} {} -- <tag>')",
            files[0]
        )));
    }

    // [Step] Read every remaining argument as a tag, even one starting with `-`
    let tags = parse_remaining(arguments)?;

    // [Case] At least one tag is required
    if tags.is_empty() {
        return Err(UsageError::new(format!(
            "{command}: no tags given ({usage})"
        )));
    }

    Ok((files, tags))
}

/// `clear-command = "clear" , file , { file } ;`
///
/// Every argument after `clear` is a file, even one starting with `-`, so
/// `clear` takes no options. To filter by a tag named `clear`, use `roz ls clear`.
pub fn parse_clear(arguments: &mut Arguments) -> Result<Command, UsageError> {
    // [Step] Consume the `clear` keyword
    *arguments = &arguments[1..];

    // [Step] Read every remaining argument as a file
    let files = parse_remaining(arguments)?;

    // [Case] At least one file is required
    if files.is_empty() {
        return Err(UsageError::new(
            "clear: no files given (usage: roz clear <file> [<file> ...])",
        ));
    }

    Ok(Command::Clear { files })
}

/// Reads every remaining argument as is: the files after `clear`, or the tags
/// after `--` in `set` and `rm`.
///
/// Each is `? any non-empty argument ? ;`. Unlike a word, it can start with
/// `-`, since nothing after `clear` or `--` is an option.
pub fn parse_remaining(arguments: &mut Arguments) -> Result<Vec<String>, UsageError> {
    // [Step] Read arguments until they run out
    let mut values = Vec::new();
    while let Some(value) = pop_first(arguments) {
        // [Case] An empty argument is neither a file nor a tag
        if value.is_empty() {
            return Err(UsageError::new("empty argument"));
        }
        values.push(value);
    }

    Ok(values)
}

/// `tags-command = "tags" ;`
///
/// `tags` takes no arguments. To filter by a tag named `tags`, use `roz ls tags`.
pub fn parse_tags_command(arguments: &mut Arguments) -> Result<Command, UsageError> {
    // [Step] Consume the `tags` keyword
    *arguments = &arguments[1..];

    // [Case] If anything follows, report the first extra argument
    if let Some(extra) = arguments.first() {
        // [Case] An option gets the same error it would anywhere else
        if extra.starts_with('-') {
            return Err(unsupported_option_error(extra));
        }
        return Err(UsageError::new(
            "tags: takes no arguments (to list entries tagged 'tags', use 'roz ls tags')",
        ));
    }

    Ok(Command::Tags)
}

/// Every flag `ls` takes, so one after a tag can be reported as out of place.
fn list_flag_names() -> Vec<&'static str> {
    [
        TAGS_FLAG_NAMES,
        NO_TAGS_FLAG_NAMES,
        ALL_FLAG_NAMES,
        SLASH_FLAG_NAMES,
        REVERSE_FLAG_NAMES,
        SIZE_FLAG_NAMES,
    ]
    .concat()
}

/// The names of `ls`'s and `find`'s show-tags and hide-tags flags.
const TAGS_FLAG_NAMES: &[&str] = &["-t", "--tags"];
const NO_TAGS_FLAG_NAMES: &[&str] = &["-T", "--no-tags"];

/// The names of the `-a`/`--all` flag, which includes hidden entries.
const ALL_FLAG_NAMES: &[&str] = &["-a", "--all"];

/// The names of the `-p`/`--slash` flag, which adds `/` after folder names.
const SLASH_FLAG_NAMES: &[&str] = &["-p", "--slash"];

/// The names of `ls`'s `-r`/`--reverse` flag, which reverses the order.
const REVERSE_FLAG_NAMES: &[&str] = &["-r", "--reverse"];

/// The names of the `-S`/`--size` flag, which sorts by size.
const SIZE_FLAG_NAMES: &[&str] = &["-S", "--size"];

/// `list-command = [ "ls" ] , { list-option } , { tag } ;`
/// `list-option = tags-option | "-a" | "--all" | "-p" | "--slash" | "-r" | "--reverse" | "-S" | "--size" ;`
///
/// The `ls` keyword is optional: `roz [<option> ...] [<tag> ...]` is shorthand
/// for `roz ls [<option> ...] [<tag> ...]`. Tags are hidden unless
/// `-t`/`--tags` is given, hidden entries are skipped unless `-a`/`--all`
/// is, folders get a `/` after their name with `-p`/`--slash`, `-S`/`--size`
/// sorts by size, and `-r`/`--reverse` reverses the order. The flags come before the tags, in any order; of `-t` and `-T`, the
/// last one wins. To filter by a tag named `ls`, use `roz ls ls`.
pub fn parse_list(arguments: &mut Arguments) -> Result<Command, UsageError> {
    // [Case] If the `ls` keyword was given, consume it
    if arguments.first().is_some_and(|first| first == "ls") {
        *arguments = &arguments[1..];
    }

    // [Step] Read flags until something else comes up
    let mut options = ListOptions::default();
    loop {
        if let Some(show_tags) = parse_tags_flag(arguments)? {
            // [Case] `-t`/`--tags` or `-T`/`--no-tags`: show or hide the tags, letting the last one win
            options.show_tags = show_tags;
        } else if parse_flag(arguments, ALL_FLAG_NAMES, false)?.is_some() {
            // [Case] `-a`/`--all`: include hidden entries
            options.all = true;
        } else if parse_flag(arguments, SLASH_FLAG_NAMES, false)?.is_some() {
            // [Case] `-p`/`--slash`: add `/` after folder names
            options.slash = true;
        } else if parse_flag(arguments, REVERSE_FLAG_NAMES, false)?.is_some() {
            // [Case] `-r`/`--reverse`: reverse the order
            options.reverse = true;
        } else if parse_flag(arguments, SIZE_FLAG_NAMES, false)?.is_some() {
            // [Case] `-S`/`--size`: sort by size
            options.by_size = true;
        } else {
            // [Case] Anything else starts the tags
            break;
        }
    }

    // [Step] Read every remaining argument as a tag, rejecting ls's flags there
    let tags = parse_tags(arguments, "ls", &list_flag_names())?;

    Ok(Command::List { tags, options })
}

/// `tags-option = "-t" | "--tags" | "-T" | "--no-tags" ;`
///
/// Returns `true` for `-t`/`--tags`, `false` for `-T`/`--no-tags`, or `None`
/// without consuming anything when the next argument is neither.
pub fn parse_tags_flag(arguments: &mut Arguments) -> Result<Option<bool>, UsageError> {
    // [Case] `-t`/`--tags`: show the tags
    if parse_flag(arguments, TAGS_FLAG_NAMES, false)?.is_some() {
        return Ok(Some(true));
    }

    // [Case] `-T`/`--no-tags`: hide the tags
    if parse_flag(arguments, NO_TAGS_FLAG_NAMES, false)?.is_some() {
        return Ok(Some(false));
    }

    // [Case] Neither: leave the argument for the caller
    Ok(None)
}

/// `{ tag }`: reads every remaining argument as a tag. One of `flag_names`
/// there is a usage error that says to move it before the tags.
pub fn parse_tags(
    arguments: &mut Arguments,
    command: &str,
    flag_names: &[&str],
) -> Result<Vec<String>, UsageError> {
    // [Step] Read words until the arguments run out
    let mut tags = Vec::new();
    while let Some(next) = arguments.first() {
        // [Case] One of the command's flags after a tag is out of place
        if let Some((name, _)) = split_flag(next)
            && flag_names.contains(&name.as_str())
        {
            return Err(UsageError::new(format!(
                "{command}: {name} must come before the tags (try 'roz {command} {name} <tag>')"
            )));
        }
        tags.push(parse_word(arguments)?);
    }

    Ok(tags)
}

/// `word = ? any non-empty argument that doesn't start with "-" ? ;`
///
/// Consumes one argument.
pub fn parse_word(arguments: &mut Arguments) -> Result<String, UsageError> {
    // [Step] Take the next argument
    let word = pop_first(arguments).unwrap_or_default();

    // [Case] An empty argument isn't a word
    if word.is_empty() {
        return Err(UsageError::new("empty argument"));
    }

    // [Case] Anything starting with `-` is an option, which isn't allowed here
    if word.starts_with('-') {
        return Err(unsupported_option_error(&word));
    }

    Ok(word)
}

/// The usage error for an option where none is allowed.
fn unsupported_option_error(option: &str) -> UsageError {
    // [Case] A `-d` that isn't the first argument
    if let Some((name, _)) = split_flag(option)
        && DIRECTORY_FLAG_NAMES.contains(&name.as_str())
    {
        return UsageError::new(
            "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')",
        );
    }

    // [Case] Any other option, since roz has none here
    UsageError::new(format!("{option}: unknown option"))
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
