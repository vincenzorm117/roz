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
    /// `ls [<tag> ...]`, or the `roz [<tag> ...]` shorthand: list the entries that have every tag.
    case list(tags: [String])
}

/// `invocation = "roz" , [ dir-option ] , [ command ] ;`
///
/// The entry point: parses everything after the program name.
func parseArguments(_ arguments: [String]) throws -> Invocation {
    var remaining = arguments[...]

    // [Step] Read the optional `-d`/`--dir`, which can only come first
    let directory = try parseDirectory(&remaining)

    // [Step] Read the optional command from what's left
    let command = try parseCommand(&remaining, directoryWasGiven: directory != nil)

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
    // [Case] If the next argument isn't any form of `-d`/`--dir`, leave it for the command
    guard let option = arguments.first, let match = option.wholeMatch(of: directoryOptionPattern) else {
        return nil
    }

    // [Step] Consume the option; its name is `-d` or `--dir` without any `=value`
    arguments.removeFirst()
    let optionName = String(match.1)
    let directory: String

    if let value = match.2 {
        // [Case] `=` form: the directory is everything after the first `=`
        directory = String(value)
    } else {
        // [Case] Space-separated form: the directory is the next argument
        guard let value = arguments.popFirst() else {
            throw UsageError(message: "\(option): missing directory (usage: roz -d <dir> ...)")
        }
        directory = value
    }

    // [Case] An empty directory, as in `-d=` or `-d ""`, is a usage error
    if directory.isEmpty {
        throw UsageError(message: "\(option): missing directory (usage: roz -d <dir> ...)")
    }

    // [Case] A directory can't start with `-`; suggest `./` to reach one whose name does
    if directory.hasPrefix("-") {
        throw UsageError(message: "\(optionName): directory can't start with '-' (try 'roz \(optionName) ./\(directory)')")
    }

    return directory
}

/// `command = list-command | list-shorthand ;`
func parseCommand(_ arguments: inout ArraySlice<String>, directoryWasGiven: Bool) throws -> Command {
    // [Case] `ls` starts a list command
    if arguments.first == "ls" {
        return try parseList(&arguments, directoryWasGiven: directoryWasGiven)
    }

    // [Case] Anything else, including no arguments at all, is the shorthand for `ls`
    return try parseListShorthand(&arguments, directoryWasGiven: directoryWasGiven)
}

/// `list-command = "ls" , { tag } ;`
func parseList(_ arguments: inout ArraySlice<String>, directoryWasGiven: Bool) throws -> Command {
    // [Step] Consume the `ls` keyword
    arguments.removeFirst()

    // [Step] Read every remaining argument as a tag
    return .list(tags: try parseTags(&arguments, directoryWasGiven: directoryWasGiven))
}

/// `list-shorthand = { tag } ;`
///
/// `roz [<tag> ...]` is shorthand for `roz ls [<tag> ...]`. To filter by a tag
/// named `ls`, use the explicit form: `roz ls ls`.
func parseListShorthand(_ arguments: inout ArraySlice<String>, directoryWasGiven: Bool) throws -> Command {
    // [Step] Read every remaining argument as a tag, exactly as `ls` does
    return .list(tags: try parseTags(&arguments, directoryWasGiven: directoryWasGiven))
}

/// `{ tag }`: reads every remaining argument as a tag.
func parseTags(_ arguments: inout ArraySlice<String>, directoryWasGiven: Bool) throws -> [String] {
    // [Step] Read words until the arguments run out
    var tags: [String] = []
    while !arguments.isEmpty {
        tags.append(try parseWord(&arguments, directoryWasGiven: directoryWasGiven))
    }

    return tags
}

/// `word = ? any non-empty argument that doesn't start with "-" ? ;`
///
/// Consumes one argument. `directoryWasGiven` picks the right message for a misplaced `-d`.
func parseWord(_ arguments: inout ArraySlice<String>, directoryWasGiven: Bool) throws -> String {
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
    if isDirectoryOption(option) {
        return UsageError(message: "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    }

    // [Case] Any other option, since roz has none here yet
    return UsageError(message: "\(option): unknown option")
}

/// Matches every form of the `-d`/`--dir` option: `-d`, `--dir`, `-d=<dir>` and
/// `--dir=<dir>`. Capture 1 is the option name; capture 2 is the value after the
/// first `=`, or `nil` in the space-separated forms.
private var directoryOptionPattern: Regex<(Substring, Substring, Substring?)> {
    /(-d|--dir)(?:=(.*))?/
}

/// Whether an argument is any form of the `-d`/`--dir` option.
private func isDirectoryOption(_ argument: String) -> Bool {
    argument.wholeMatch(of: directoryOptionPattern) != nil
}
