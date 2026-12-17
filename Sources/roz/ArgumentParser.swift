import Foundation

// Parses roz's command line by following the grammar in grammar.md, one
// function per grammar rule. Each `parse…` function consumes the arguments
// its rule matches from the front of `arguments` and throws a `UsageError`
// when they don't fit.

/// A usage error found while reading the command line. Roz prints it and exits with code 2.
struct UsageError: Error {
    let message: String
}

/// A fully parsed command line: the `invocation` rule. Parsed once in
/// `main.swift` and passed whole to the functions that need it.
struct Invocation {
    /// The directory Roz works in: the `-d`/`--dir` value exactly as typed, or
    /// the directory Roz was run from when no `-d` was given.
    var directory: String

    /// Whether `-d`/`--dir` was given on the command line.
    var directoryWasGiven: Bool

    /// The command to run. Without `ls`, this is the `roz [<tag> ...]` shorthand for `ls`.
    var command: Command
}

/// The `command` rule: what Roz was asked to do.
enum Command {
    /// `ls [<option> ...] [<tag> ...]`, or the `roz [<option> ...] [<tag> ...]`
    /// shorthand: list the entries that have every tag, as `options` say.
    case list(tags: [String], options: ListOptions)

    /// `set <file> [<file> ...] -- <tag> [<tag> ...]`: add the tags to the files.
    case set(tags: [String], files: [String])

    /// `tags`: list every tag in use, with counts.
    case tags

    /// `clear <file> [<file> ...]`: remove every tag from the files.
    case clear(files: [String])

    /// `rm <file> [<file> ...] -- <tag> [<tag> ...]`: remove the tags from the files.
    case remove(tags: [String], files: [String])

    /// `help`, `-h` or `--help`: show the help text.
    case help

    /// `version` or `--version`: show the version number.
    case version

    /// `find [<option> ...] [<tag> ...]`: search the whole tree for entries with
    /// every tag, or list every entry, as `options` say.
    case find(tags: [String], options: FindOptions)

    /// `search <tag> [<tag> ...]`: ask Spotlight for every file on the computer
    /// (or in the `-d` folder) with every tag.
    case search(tags: [String])
}

/// How `roz ls` lists entries, as set by its flags.
struct ListOptions: Equatable {
    /// `-t`/`--tags`: show each entry's tags after its name. Off by default, or with `-T`/`--no-tags`.
    var showTags = false

    /// `-a`/`--all`: include hidden entries.
    var all = false

    /// `-p`/`--slash`: add `/` after each folder's name.
    var slash = false

    /// `-r`/`--reverse`: list in reverse order.
    var reverse = false

    /// `-S`/`--size`: sort by size, largest first, instead of by name.
    var bySize = false
}

/// How `roz find` searches and prints, as set by its flags.
struct FindOptions: Equatable {
    /// `-b`/`--breadth` (the default) or `-d`/`--depth`: the order to walk the tree in.
    var order = SearchOrder.breadthFirst

    /// `-t`/`--tags`: show each match's tags after its path. Off by default, or with `-T`/`--no-tags`.
    var showTags = false

    /// `-a`/`--all`: include hidden entries, and search inside hidden folders.
    var all = false

    /// `-p`/`--slash`: add `/` after each folder's path.
    var slash = false

    /// `-S`/`--size`: print the matches sorted by size, largest first, once the search is done.
    var bySize = false
}

/// `invocation = "roz" , [ dir-option ] , [ command ] ;`
///
/// The entry point: parses everything after the program name.
func parseArguments(_ arguments: [String]) throws -> Invocation {
    var remaining = arguments[...]

    // [Step] Read the optional `-d`/`--dir`, which can only come first
    let directory = try parseDirectory(&remaining)

    // [Step] Read the optional command from what's left
    let command = try parseCommand(&remaining)

    // [Step] Fall back to the directory Roz was run from when no `-d` was given
    return Invocation(
        directory: directory ?? FileManager.default.currentDirectoryPath,
        directoryWasGiven: directory != nil,
        command: command
    )
}

/// `dir-option = ( "-d" | "--dir" ) , directory | "-d=" directory | "--dir=" directory ;`
///
/// Returns the directory, or `nil` without consuming anything when the next
/// argument isn't `-d`/`--dir`.
func parseDirectory(_ arguments: inout ArraySlice<String>) throws -> String? {
    // [Case] If the next argument isn't `-d`/`--dir`, leave it for the command
    guard let flag = try parseFlag(&arguments, names: directoryFlagNames, takesValue: true),
          let directory = flag.value else {
        return nil
    }

    // [Case] A directory can't start with `-`; suggest `./` to reach one whose name does
    if directory.hasPrefix("-") {
        throw UsageError(message: "\(flag.name): directory can't start with '-' (try 'roz \(flag.name) ./\(directory)')")
    }

    return directory
}

/// A flag read by `parseFlag`: the name it was given as, and its value if it takes one.
struct Flag {
    /// The flag's name as typed, without any `=value`, such as `-d` or `--dir`.
    let name: String

    /// The flag's value, or `nil` for a flag that doesn't take one.
    let value: String?
}

/// Reads one flag from the front of `arguments`, if it's one of `names`.
///
/// A flag that doesn't take a value is written alone (`-v`, `--verbose`). A flag
/// that takes a value is written `-a value`, `-a=value`, `--dir value` or
/// `--dir=value`. Returns `nil` without consuming anything when the next
/// argument isn't one of `names`.
func parseFlag(_ arguments: inout ArraySlice<String>, names: [String], takesValue: Bool) throws -> Flag? {
    // [Case] If the next argument isn't one of these flags, leave it alone
    guard let argument = arguments.first,
          let (name, equalsValue) = splitFlag(argument),
          names.contains(name) else {
        return nil
    }

    // [Step] Consume the flag
    arguments.removeFirst()

    // [Case] A flag without a value can't be given one with `=`
    if !takesValue {
        if equalsValue != nil {
            throw UsageError(message: "\(name): doesn't take a value")
        }
        return Flag(name: name, value: nil)
    }

    // [Step] Take the value from after the `=`, or else from the next argument
    guard let value = equalsValue ?? arguments.popFirst(), !value.isEmpty else {
        // [Case] A missing or empty value, as in `-d`, `-d=` or `-d ""`, is a usage error
        throw UsageError(message: "\(name): missing value")
    }

    return Flag(name: name, value: value)
}

/// `command = help-command | version-command | find-command | search-command | set-command | rm-command | tags-command | clear-command | list-command ;`
func parseCommand(_ arguments: inout ArraySlice<String>) throws -> Command {
    // [Case] `help`, `-h` or `--help` asks for the help text
    if let first = arguments.first, helpNames.contains(first) {
        try parseAlone(&arguments)
        return .help
    }

    // [Case] `version` or `--version` asks for the version number
    if let first = arguments.first, versionNames.contains(first) {
        try parseAlone(&arguments)
        return .version
    }

    // [Case] `find` starts a find command
    if arguments.first == "find" {
        return try parseFind(&arguments)
    }

    // [Case] `search` starts a search command
    if arguments.first == "search" {
        return try parseSearch(&arguments)
    }

    // [Case] `set` starts a set command
    if arguments.first == "set" {
        return try parseSet(&arguments)
    }

    // [Case] `rm` starts an rm command
    if arguments.first == "rm" {
        return try parseRemove(&arguments)
    }

    // [Case] `tags` starts a tags command
    if arguments.first == "tags" {
        return try parseTagsCommand(&arguments)
    }

    // [Case] `clear` starts a clear command
    if arguments.first == "clear" {
        return try parseClear(&arguments)
    }

    // [Case] Anything else is `ls`, which can be written without the keyword
    return try parseList(&arguments)
}

/// The names `help-command` can be given as.
private let helpNames = ["help", "-h", "--help"]

/// The names `version-command` can be given as.
private let versionNames = ["version", "--version"]

/// `help-command = "help" | "-h" | "--help" ;` and `version-command = "version" | "--version" ;`
///
/// Consumes the keyword, which must be the last argument. To filter by a tag
/// named `help` or `version`, use `roz ls help` or `roz ls version`.
func parseAlone(_ arguments: inout ArraySlice<String>) throws {
    // [Step] Consume the keyword
    let keyword = arguments.removeFirst()

    // [Case] If anything follows, it's a usage error
    if !arguments.isEmpty {
        throw UsageError(message: "\(keyword): takes no arguments")
    }
}

/// The names of `find`'s breadth-first and depth-first flags.
private let breadthFlagNames = ["-b", "--breadth"]
private let depthFlagNames = ["-d", "--depth"]

/// The names of `ls`'s and `find`'s show-tags and hide-tags flags.
private let tagsFlagNames = ["-t", "--tags"]
private let noTagsFlagNames = ["-T", "--no-tags"]

/// The names of the `-a`/`--all` flag, which includes hidden entries.
private let allFlagNames = ["-a", "--all"]

/// The names of the `-p`/`--slash` flag, which adds `/` after folder names.
private let slashFlagNames = ["-p", "--slash"]

/// The names of `ls`'s `-r`/`--reverse` flag, which reverses the order.
private let reverseFlagNames = ["-r", "--reverse"]

/// The names of the `-S`/`--size` flag, which sorts by size.
private let sizeFlagNames = ["-S", "--size"]

/// Every flag `ls` takes, so one after a tag can be reported as out of place.
private let listFlagNames = tagsFlagNames + noTagsFlagNames + allFlagNames + slashFlagNames + reverseFlagNames + sizeFlagNames

/// Every flag `find` takes, so one after a tag can be reported as out of place.
private let findFlagNames = breadthFlagNames + depthFlagNames + tagsFlagNames + noTagsFlagNames + allFlagNames + slashFlagNames + sizeFlagNames

/// `find-command = "find" , { find-option } , { tag } ;`
/// `find-option = order-option | tags-option | "-a" | "--all" | "-p" | "--slash" | "-S" | "--size" ;`
/// `order-option = "-b" | "--breadth" | "-d" | "--depth" ;`
///
/// With no tags, every entry matches. The search is breadth-first, tags are
/// hidden, and hidden entries are skipped unless a flag says otherwise. The
/// flags come before the tags, in any order, and the last of each kind wins. After `find`, `-d` means `--depth`;
/// `--dir` is still an error. To filter by a tag named `find`, use `roz ls find`.
func parseFind(_ arguments: inout ArraySlice<String>) throws -> Command {
    // [Step] Consume the `find` keyword
    arguments.removeFirst()
    var options = FindOptions()

    // [Step] Read flags until something else comes up, letting the last of each kind win
    while true {
        if try parseFlag(&arguments, names: breadthFlagNames, takesValue: false) != nil {
            // [Case] `-b`/`--breadth`: search breadth-first
            options.order = .breadthFirst
        } else if try parseFlag(&arguments, names: depthFlagNames, takesValue: false) != nil {
            // [Case] `-d`/`--depth`: search depth-first
            options.order = .depthFirst
        } else if let tagsFlag = try parseTagsFlag(&arguments) {
            // [Case] `-t`/`--tags` or `-T`/`--no-tags`: show or hide each match's tags
            options.showTags = tagsFlag
        } else if try parseFlag(&arguments, names: allFlagNames, takesValue: false) != nil {
            // [Case] `-a`/`--all`: include hidden entries and search hidden folders
            options.all = true
        } else if try parseFlag(&arguments, names: slashFlagNames, takesValue: false) != nil {
            // [Case] `-p`/`--slash`: add `/` after folder paths
            options.slash = true
        } else if try parseFlag(&arguments, names: sizeFlagNames, takesValue: false) != nil {
            // [Case] `-S`/`--size`: sort the matches by size
            options.bySize = true
        } else {
            // [Case] Anything else starts the tags
            break
        }
    }

    // [Step] Read every remaining argument as a tag, rejecting find's flags there
    let tags = try parseTags(&arguments, command: "find", flagNames: findFlagNames)

    return .find(tags: tags, options: options)
}

/// `search-command = "search" , tag , { tag } ;`
///
/// `search` takes no options, and needs at least one tag. To filter by a tag
/// named `search`, use `roz ls search`.
func parseSearch(_ arguments: inout ArraySlice<String>) throws -> Command {
    // [Step] Consume the `search` keyword
    arguments.removeFirst()

    // [Step] Read every remaining argument as a tag
    let tags = try parseTags(&arguments, command: "search", flagNames: [])

    // [Case] At least one tag is required, so the whole computer isn't listed
    if tags.isEmpty {
        throw UsageError(message: "search: no tags given (usage: roz search <tag> [<tag> ...])")
    }

    return .search(tags: tags)
}

/// `tags-option = "-t" | "--tags" | "-T" | "--no-tags" ;`
///
/// Returns `true` for `-t`/`--tags`, `false` for `-T`/`--no-tags`, or `nil`
/// without consuming anything when the next argument is neither.
func parseTagsFlag(_ arguments: inout ArraySlice<String>) throws -> Bool? {
    // [Case] `-t`/`--tags`: show the tags
    if try parseFlag(&arguments, names: tagsFlagNames, takesValue: false) != nil {
        return true
    }

    // [Case] `-T`/`--no-tags`: hide the tags
    if try parseFlag(&arguments, names: noTagsFlagNames, takesValue: false) != nil {
        return false
    }

    // [Case] Neither: leave the argument for the caller
    return nil
}

/// `set-command = "set" , file-word , { file-word } , "--" , tag-arg , { tag-arg } ;`
///
/// To filter by a tag named `set`, use `roz ls set`.
func parseSet(_ arguments: inout ArraySlice<String>) throws -> Command {
    let (files, tags) = try parseFilesThenTags(&arguments, command: "set")
    return .set(tags: tags, files: files)
}

/// `rm-command = "rm" , file-word , { file-word } , "--" , tag-arg , { tag-arg } ;`
///
/// To filter by a tag named `rm`, use `roz ls rm`.
func parseRemove(_ arguments: inout ArraySlice<String>) throws -> Command {
    let (files, tags) = try parseFilesThenTags(&arguments, command: "rm")
    return .remove(tags: tags, files: files)
}

/// `command , file-word , { file-word } , "--" , tag-arg , { tag-arg }`: the
/// shape shared by `set` and `rm`. Files come before `--` and tags after it.
/// A file before `--` can't start with `-`, since that would be an option
/// (`./-notes.txt` reaches one that does). A tag after `--` can.
func parseFilesThenTags(_ arguments: inout ArraySlice<String>, command: String) throws -> (files: [String], tags: [String]) {
    // [Step] Consume the command keyword
    arguments.removeFirst()
    let usage = "usage: roz \(command) <file> [<file> ...] -- <tag> [<tag> ...]"

    // [Step] Read files up to the `--` separator
    var files: [String] = []
    while let next = arguments.first, next != "--" {
        files.append(try parseWord(&arguments))
    }

    // [Case] At least one file is required
    if files.isEmpty {
        throw UsageError(message: "\(command): no files given (\(usage))")
    }

    // [Case] The `--` separator is required, so a tag is never mistaken for a file
    guard arguments.popFirst() == "--" else {
        throw UsageError(message: "\(command): missing '--' between files and tags (try 'roz \(command) \(files[0]) -- <tag>')")
    }

    // [Step] Read every remaining argument as a tag, even one starting with `-`
    let tags = try parseRemaining(&arguments)

    // [Case] At least one tag is required
    if tags.isEmpty {
        throw UsageError(message: "\(command): no tags given (\(usage))")
    }

    return (files, tags)
}

/// `tags-command = "tags" ;`
///
/// `tags` takes no arguments. To filter by a tag named `tags`, use `roz ls tags`.
func parseTagsCommand(_ arguments: inout ArraySlice<String>) throws -> Command {
    // [Step] Consume the `tags` keyword
    arguments.removeFirst()

    // [Case] If anything follows, report the first extra argument
    if let extra = arguments.first {
        // [Case] An option gets the same error it would anywhere else
        if extra.hasPrefix("-") {
            throw unsupportedOptionError(extra)
        }
        throw UsageError(message: "tags: takes no arguments (to list entries tagged 'tags', use 'roz ls tags')")
    }

    return .tags
}

/// `clear-command = "clear" , file , { file } ;`
///
/// Every argument after `clear` is a file, even one starting with `-`, so
/// `clear` takes no options. To filter by a tag named `clear`, use `roz ls clear`.
func parseClear(_ arguments: inout ArraySlice<String>) throws -> Command {
    // [Step] Consume the `clear` keyword
    arguments.removeFirst()

    // [Step] Read every remaining argument as a file
    let files = try parseRemaining(&arguments)

    // [Case] At least one file is required
    if files.isEmpty {
        throw UsageError(message: "clear: no files given (usage: roz clear <file> [<file> ...])")
    }

    return .clear(files: files)
}

/// Reads every remaining argument as is: the files after `clear`, or the tags
/// after `--` in `set` and `rm`.
///
/// Each is `? any non-empty argument ? ;`. Unlike a word, it can start with
/// `-`, since nothing after `clear` or `--` is an option.
func parseRemaining(_ arguments: inout ArraySlice<String>) throws -> [String] {
    // [Step] Read arguments until they run out
    var values: [String] = []
    while let value = arguments.popFirst() {
        // [Case] An empty argument is neither a file nor a tag
        if value.isEmpty {
            throw UsageError(message: "empty argument")
        }
        values.append(value)
    }

    return values
}

/// `list-command = [ "ls" ] , { list-option } , { tag } ;`
/// `list-option = tags-option | "-a" | "--all" | "-p" | "--slash" | "-r" | "--reverse" | "-S" | "--size" ;`
///
/// The `ls` keyword is optional: `roz [<option> ...] [<tag> ...]` is shorthand
/// for `roz ls [<option> ...] [<tag> ...]`. Tags are hidden unless
/// `-t`/`--tags` is given, hidden entries are skipped unless `-a`/`--all` is,
/// folders get a `/` after their name with `-p`/`--slash`, `-S`/`--size` sorts
/// by size, and `-r`/`--reverse` reverses the order. The flags come before the tags, in any order; of `-t` and `-T`, the last
/// one wins. To filter by a tag named `ls`, use `roz ls ls`.
func parseList(_ arguments: inout ArraySlice<String>) throws -> Command {
    // [Case] If the `ls` keyword was given, consume it
    if arguments.first == "ls" {
        arguments.removeFirst()
    }

    // [Step] Read flags until something else comes up
    var options = ListOptions()
    while true {
        if let tagsFlag = try parseTagsFlag(&arguments) {
            // [Case] `-t`/`--tags` or `-T`/`--no-tags`: show or hide the tags, letting the last one win
            options.showTags = tagsFlag
        } else if try parseFlag(&arguments, names: allFlagNames, takesValue: false) != nil {
            // [Case] `-a`/`--all`: include hidden entries
            options.all = true
        } else if try parseFlag(&arguments, names: slashFlagNames, takesValue: false) != nil {
            // [Case] `-p`/`--slash`: add `/` after folder names
            options.slash = true
        } else if try parseFlag(&arguments, names: reverseFlagNames, takesValue: false) != nil {
            // [Case] `-r`/`--reverse`: reverse the order
            options.reverse = true
        } else if try parseFlag(&arguments, names: sizeFlagNames, takesValue: false) != nil {
            // [Case] `-S`/`--size`: sort by size
            options.bySize = true
        } else {
            // [Case] Anything else starts the tags
            break
        }
    }

    // [Step] Read every remaining argument as a tag, rejecting ls's flags there
    let tags = try parseTags(&arguments, command: "ls", flagNames: listFlagNames)

    return .list(tags: tags, options: options)
}

/// `{ tag }`: reads every remaining argument as a tag. One of `flagNames`
/// there is a usage error that says to move it before the tags.
func parseTags(_ arguments: inout ArraySlice<String>, command: String, flagNames: [String]) throws -> [String] {
    // [Step] Read words until the arguments run out
    var tags: [String] = []
    while let next = arguments.first {
        // [Case] One of the command's flags after a tag is out of place
        if let name = splitFlag(next)?.name, flagNames.contains(name) {
            throw UsageError(message: "\(command): \(name) must come before the tags (try 'roz \(command) \(name) <tag>')")
        }
        tags.append(try parseWord(&arguments))
    }

    return tags
}

/// `word = ? any non-empty argument that doesn't start with "-" ? ;`
///
/// Consumes one argument.
func parseWord(_ arguments: inout ArraySlice<String>) throws -> String {
    // [Step] Take the next argument
    let word = arguments.removeFirst()

    // [Case] An empty argument isn't a word
    if word.isEmpty {
        throw UsageError(message: "empty argument")
    }

    // [Case] Anything starting with `-` is an option, which isn't allowed here
    if word.hasPrefix("-") {
        throw unsupportedOptionError(word)
    }

    return word
}

/// The usage error for an option where none is allowed.
private func unsupportedOptionError(_ option: String) -> UsageError {
    // [Case] A `-d` that isn't the first argument
    if let name = splitFlag(option)?.name, directoryFlagNames.contains(name) {
        return UsageError(message: "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    }

    // [Case] Any other option, since roz has none here yet
    return UsageError(message: "\(option): unknown option")
}

/// The names the `-d`/`--dir` flag can be given as.
private let directoryFlagNames = ["-d", "--dir"]

/// Matches a flag, with or without an `=value`:
/// - capture 1, the name: a short flag (`-` and one letter, as in `-d`) or a long
///   flag (`--`, a letter, then letters, digits or dashes, as in `--dry-run`);
/// - capture 2, the value: everything after the first `=` (which may be empty or
///   contain more `=`s), or `nil` when there's no `=`.
///
/// `-`, `--`, `-dx`, `---x` and `--=x` don't match, so they're never read as flags.
private var flagPattern: Regex<(Substring, Substring, Substring?)> {
    /(-[A-Za-z]|--[A-Za-z][A-Za-z0-9-]*)(?:=(.*))?/
}

/// Splits a flag into its name and `=value`, or returns `nil` when the argument isn't a flag.
private func splitFlag(_ argument: String) -> (name: String, value: String?)? {
    // [Case] If the argument isn't shaped like a flag, there's nothing to split
    guard let match = argument.wholeMatch(of: flagPattern) else {
        return nil
    }

    // [Step] Return the name and, when there's an `=`, the value after it
    return (String(match.1), match.2.map(String.init))
}
