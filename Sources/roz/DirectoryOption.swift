import Foundation

/// A usage error found while reading the command line. Roz prints it and exits with code 2.
struct UsageError: Error {
    let message: String
}

/// The global options given right after `roz`, plus the arguments that follow
/// them. Parsed once in `main.swift` and passed whole to the functions that need it.
struct GlobalOptions {
    /// The directory Roz works in, and whether `-d`/`--dir` put it there.
    struct Directory {
        /// The `-d`/`--dir` value exactly as typed, or the directory Roz was
        /// run from when no `-d` was given.
        var path: String

        /// Whether `-d`/`--dir` was given on the command line.
        var wasGiven: Bool
    }

    var directory: Directory

    /// The arguments after the global options: the subcommand and its arguments.
    var commandArguments: [String]
}

/// Reads the global `-d`/`--dir` option from the start of the arguments.
///
/// Accepts `-d <dir>`, `-d=<dir>`, `--dir <dir>` or `--dir=<dir>`, given at most
/// once and only right after `roz`. Returns the options that were set and the
/// arguments that follow them.
func parseDirectoryOption(_ arguments: [String]) throws -> GlobalOptions {
    // [Case] If there are no arguments, there's no directory and nothing else to read
    guard let first = arguments.first else {
        return GlobalOptions(
            directory: GlobalOptions.Directory(
                path: FileManager.default.currentDirectoryPath,
                wasGiven: false
            ),
            commandArguments: []
        )
    }

    let directory: String?
    let rest: [String]

    if first == "-d" || first == "--dir" {
        // [Case] Space-separated form: the next argument is always the value, even if it starts with `-`
        guard arguments.count > 1 else {
            throw UsageError(message: "\(first): missing directory (usage: roz -d <dir> ...)")
        }
        directory = arguments[1]
        rest = Array(arguments.dropFirst(2))
    } else if let equalsValue = directoryValue(fromEqualsForm: first) {
        // [Case] `=` form: the value is everything after the first `=`
        directory = equalsValue
        rest = Array(arguments.dropFirst())
    } else {
        // [Case] The first argument isn't a directory option, so there's no directory
        directory = nil
        rest = arguments
    }

    // [Case] An empty value, as in `-d=` or `-d ""`, is a usage error
    if directory?.isEmpty == true {
        throw UsageError(message: "\(first): missing directory (usage: roz -d <dir> ...)")
    }

    // [Step] Reject any other `-d`/`--dir` in the remaining arguments
    if rest.contains(where: isDirectoryOption) {
        // [Case] A directory was already given, so a second one is a usage error
        if directory != nil {
            throw UsageError(message: "-d/--dir can only be given once")
        }

        // [Case] No directory came first, so this one is in the wrong place
        throw UsageError(message: "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    }

    // [Step] Fall back to the directory Roz was run from when no `-d` was given
    return GlobalOptions(
        directory: GlobalOptions.Directory(
            path: directory ?? FileManager.default.currentDirectoryPath,
            wasGiven: directory != nil
        ),
        commandArguments: rest
    )
}

/// Changes the working directory into the `-d` directory, if one was given.
/// Returns `false` after printing an error if it can't be entered.
func enterDirectory(_ options: GlobalOptions) -> Bool {
    // [Case] If no `-d` directory was given, Roz is already in the right directory
    guard options.directory.wasGiven else {
        return true
    }

    // [Step] Expand a leading `~`, which the shell doesn't do in the `--dir=~/x` form
    let path = (options.directory.path as NSString).expandingTildeInPath

    // [Case] If the directory doesn't exist, isn't a directory, or can't be entered, report why
    if chdir(path) != 0 {
        let reason = String(cString: strerror(errno))
        printError("-d \(options.directory.path): \(reason)")
        return false
    }

    return true
}

/// Returns the value of `-d=<dir>` or `--dir=<dir>`, or `nil` for any other argument.
private func directoryValue(fromEqualsForm argument: String) -> String? {
    // [Step] Check both `=` prefixes and return what follows the matching one
    for prefix in ["-d=", "--dir="] where argument.hasPrefix(prefix) {
        return String(argument.dropFirst(prefix.count))
    }
    return nil
}

/// Whether an argument is any form of the `-d`/`--dir` option.
private func isDirectoryOption(_ argument: String) -> Bool {
    argument == "-d" || argument == "--dir" || directoryValue(fromEqualsForm: argument) != nil
}
