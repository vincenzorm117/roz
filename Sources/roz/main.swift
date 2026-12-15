import Foundation

// [Step] Drop the program name so only the user's arguments remain
let arguments = Array(CommandLine.arguments.dropFirst())

// [Case] If the first argument is `ls`, list the entries that have the remaining arguments as tags
if arguments.first == "ls" {
    exit(runList(tags: Array(arguments.dropFirst())))
}

// [Case] Otherwise, just print the program name
print("roz")
