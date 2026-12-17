import Foundation

// [Step] Drop the program name so only the user's arguments remain
let arguments = Array(CommandLine.arguments.dropFirst())

// [Step] Parse the arguments by following the grammar in grammar.md
let invocation: Invocation
do {
    invocation = try parseArguments(arguments)
} catch let error as UsageError {
    // [Case] If the arguments don't fit the grammar, report it and exit with a usage error
    printError(error.message)
    exit(2)
}

// [Step] Run `help` and the version commands before entering the directory, since they accept `-d` but ignore it
switch invocation.command {
case .help:
    // [Case] `help`, `-h` or `--help`: print the help text
    exit(runHelp())
case .version:
    // [Case] `version` or `--version`: print the version number
    exit(runVersion())
default:
    // [Case] Any other command runs in the `-d` directory, below
    break
}

// [Case] If a `-d` directory was given but can't be entered, exit without running anything
if !enterDirectory(invocation) {
    exit(1)
}

// [Step] Run the parsed command
switch invocation.command {
case .find(let tags, let options):
    // [Case] `find`: search the whole tree for entries with every given tag
    exit(runFind(tags: tags, options: options))
case .search(let tags):
    // [Case] `search`: ask Spotlight for every file with every given tag, on the whole computer or only in the `-d` folder
    exit(runSearch(tags: tags, onlyInWorkingDirectory: invocation.directoryWasGiven))
case .list(let tags, let options):
    // [Case] `ls`, or the `roz [<tag> ...]` shorthand: list the entries that have every given tag
    exit(runList(tags: tags, options: options))
case .set(let tags, let files):
    // [Case] `set`: add the given tags to the given files
    exit(runSet(tags: tags, files: files))
case .remove(let tags, let files):
    // [Case] `rm`: remove the given tags from the given files
    exit(runRemove(tags: tags, files: files))
case .tags:
    // [Case] `tags`: list every tag in use, with counts
    exit(runTags())
case .clear(let files):
    // [Case] `clear`: remove every tag from the given files
    exit(runClear(files: files))
case .help, .version:
    // [Case] Already run above, before entering the directory
    break
}
