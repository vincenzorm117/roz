import Foundation

// [Step] Drop the program name so only the user's arguments remain
let arguments = Array(CommandLine.arguments.dropFirst())

// [Step] Read the global `-d`/`--dir` option, which must come right after `roz`
let directory: String?
let commandArguments: [String]
do {
    (directory, commandArguments) = try parseDirectoryOption(arguments)
} catch let error as UsageError {
    // [Case] If the options are malformed or misplaced, report it and exit with a usage error
    printError(error.message)
    exit(2)
}

// [Case] If a `-d` directory was given but can't be entered, exit without running anything
if let directory, !enterDirectory(directory) {
    exit(1)
}

// [Case] If the first argument is `ls`, list the entries that have the remaining arguments as tags
if commandArguments.first == "ls" {
    exit(runList(tags: Array(commandArguments.dropFirst())))
}

// [Case] Otherwise, just print the program name
print("roz")
