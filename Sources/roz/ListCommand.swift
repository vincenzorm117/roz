import Foundation

/// `roz ls [<tag> ...]`: prints the entries of the current directory that have
/// every given Finder tag, or every entry when no tags are given, in two
/// columns: the entry's name, then its tags separated by commas. Tag names
/// match without regard to case, as in Finder. Hidden entries are skipped.
/// Returns the exit code.
func runList(tags: [String]) -> Int32 {
    // [Case] If the directory can't be read, exit with an error (the problem was already reported)
    guard let (entries, failed) = readTaggedEntries(for: "ls") else {
        return 1
    }

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case
    let wanted = Set(tags.map { $0.lowercased() })

    // [Step] Keep the entries that have every wanted tag (with no wanted tags, every entry is kept)
    let matches = entries.filter { wanted.isSubset(of: Set($0.tags.map { $0.lowercased() })) }

    // [Step] Print each match's name, then its tags
    printColumns(matches.map { ($0.name, $0.tags.joined(separator: ", ")) })

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    return failed ? 1 : 0
}

/// Prints `roz: <message>` to standard error.
func printError(_ message: String) {
    FileHandle.standardError.write(Data("roz: \(message)\n".utf8))
}
