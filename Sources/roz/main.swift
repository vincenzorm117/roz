import Foundation

let arguments = Array(CommandLine.arguments.dropFirst())

if arguments.first == "ls" {
    exit(runList(tags: Array(arguments.dropFirst())))
}

print("roz")
