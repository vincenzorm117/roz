import Foundation

/// A usage error found while reading the command line. Roz prints it and exits with code 2.
struct UsageError: Error {
    let message: String
}

/// Reads the global `-d`/`--dir` options from the start of the arguments.
///
/// Accepts `-d <dir>`, `-d=<dir>`, `--dir <dir>` and `--dir=<dir>`, repeated any
/// number of times, but only right after `roz`. Returns the directories in order
/// and the arguments that follow them.
func parseDirectoryOptions(_ arguments: [String]) throws -> (directories: [String], rest: [String]) {
    var directories: [String] = []
    var index = 0

    // [Step] Read `-d`/`--dir` options from the front until the first argument that isn't one
    while index < arguments.count {
        let argument = arguments[index]
        let value: String

        if argument == "-d" || argument == "--dir" {
            // [Case] Space-separated form: the next argument is always the value, even if it starts with `-`
            guard index + 1 < arguments.count else {
                throw UsageError(message: "\(argument): missing directory (usage: roz -d <dir> ...)")
            }
            value = arguments[index + 1]
            index += 2
        } else if let equalsValue = directoryValue(fromEqualsForm: argument) {
            // [Case] `=` form: the value is everything after the first `=`
            value = equalsValue
            index += 1
        } else {
            // [Case] Not a directory option, so the global options are over
            break
        }

        // [Case] An empty value, as in `-d=` or `-d ""`, is a usage error
        guard !value.isEmpty else {
            throw UsageError(message: "\(argument): missing directory (usage: roz -d <dir> ...)")
        }
        directories.append(value)
    }

    let rest = Array(arguments[index...])

    // [Case] A `-d`/`--dir` anywhere later is a usage error, since it only works right after `roz`
    if rest.contains(where: isDirectoryOption) {
        throw UsageError(message: "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    }

    return (directories, rest)
}

/// Changes the working directory into each directory in turn, so each one is
/// relative to the one before, like running `cd` several times. Returns `false`
/// after printing an error if any directory can't be entered.
func enterDirectories(_ directories: [String]) -> Bool {
    // [Step] Enter each directory in order
    for directory in directories {
        // [Step] Expand a leading `~`, which the shell doesn't do in the `--dir=~/x` form
        let path = (directory as NSString).expandingTildeInPath

        // [Case] If the directory doesn't exist, isn't a directory, or can't be entered, report why and stop
        if chdir(path) != 0 {
            let reason = String(cString: strerror(errno))
            printError("-d \(directory): \(reason)")
            return false
        }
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
