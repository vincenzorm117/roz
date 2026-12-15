import Foundation

/// `roz set <tag> [<tag> ...] -- <file> [<file> ...]`: adds the tags to each file,
/// keeping the tags (and their colors) it already has. A tag the file already
/// has, in any case, is left as it is. Every file must exist before any is
/// tagged. A symlink's target is tagged. Returns the exit code.
func runSet(tags: [String], files: [String]) -> Int32 {
    // [Case] A tag can't contain a newline, since that separates a tag's name from its color
    if let bad = tags.first(where: { $0.contains("\n") }) {
        printError("set: tag can't contain a newline: \(bad.debugDescription)")
        return 2
    }

    // [Case] If any file is missing, tag nothing (each missing file was already reported)
    if !allFilesExist(files, for: "set") {
        return 1
    }

    var exitCode: Int32 = 0

    // [Step] Tag each file, carrying on past failures so one bad file doesn't stop the rest
    for file in files {
        do {
            try addTags(tags, to: file)
        } catch {
            // [Case] If the file can't be tagged, report it and remember the failure
            printError("set: \(file): \(error.localizedDescription)")
            exitCode = 1
        }
    }

    // [Step] Exit with 1 if any file couldn't be tagged, otherwise 0
    return exitCode
}

/// Adds `tags` to the file at `path`, skipping any it already has (ignoring case).
/// The colors of the tags the file already had are kept.
private func addTags(_ tags: [String], to path: String) throws {
    let url = URL(fileURLWithPath: path)

    // [Step] Read the file's current tag names
    var names = try url.resourceValues(forKeys: [.tagNamesKey]).tagNames ?? []

    // [Step] Note the names it already has, lowercased, since tags match without regard to case
    var existing = Set(names.map { $0.lowercased() })

    // [Step] Append each new tag unless the file already has it
    for tag in tags where !existing.contains(tag.lowercased()) {
        names.append(tag)
        existing.insert(tag.lowercased())
    }

    // [Step] Write the names back through NSURL, since URLResourceValues can only set tags on macOS 26 and later
    try (url as NSURL).setResourceValue(names, forKey: .tagNamesKey)
}

/// Whether every file in `files` exists, reporting each one that doesn't as
/// `roz: <command>: <file>: No such file or directory`. A symlink is followed,
/// so a broken one counts as missing.
func allFilesExist(_ files: [String], for command: String) -> Bool {
    // [Step] Find the files that don't exist
    let missing = files.filter { !FileManager.default.fileExists(atPath: $0) }

    // [Step] Report each missing file
    for file in missing {
        printError("\(command): \(file): No such file or directory")
    }

    return missing.isEmpty
}
