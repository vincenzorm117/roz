import Foundation

/// `roz rm <file> [<file> ...] -- <tag> [<tag> ...]`: removes the tags from each
/// file, keeping its other tags (and their colors). Tags match without regard
/// to case, and a tag the file doesn't have is ignored. Every file must exist
/// before any is changed. A symlink's target is changed. Returns the exit code.
func runRemove(tags: [String], files: [String]) -> Int32 {
    // [Case] If any file is missing, change nothing (each missing file was already reported)
    if !allFilesExist(files, for: "rm") {
        return 1
    }

    var exitCode: Int32 = 0

    // [Step] Remove the tags from each file, carrying on past failures so one bad file doesn't stop the rest
    for file in files {
        do {
            try removeTags(tags, from: file)
        } catch {
            // [Case] If the file can't be changed, report it and remember the failure
            printError("rm: \(file): \(error.localizedDescription)")
            exitCode = 1
        }
    }

    // [Step] Exit with 1 if any file couldn't be changed, otherwise 0
    return exitCode
}

/// Removes `tags` from the file at `path`, ignoring case.
private func removeTags(_ tags: [String], from path: String) throws {
    let url = URL(fileURLWithPath: path)

    // [Step] Read the file's current tag names
    let names = try url.resourceValues(forKeys: [.tagNamesKey]).tagNames ?? []

    // [Step] Lowercase the tags to remove, since tags match without regard to case
    let unwanted = Set(tags.map { $0.lowercased() })

    // [Step] Keep the names that aren't being removed
    let kept = names.filter { !unwanted.contains($0.lowercased()) }

    // [Case] If the file has none of the tags, leave it untouched
    if kept.count == names.count {
        return
    }

    // [Step] Write the remaining names back through NSURL, since URLResourceValues can only set tags on macOS 26 and later
    try (url as NSURL).setResourceValue(kept, forKey: .tagNamesKey)
}
