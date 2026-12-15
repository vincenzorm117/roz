import Foundation

/// The extended attribute Finder stores a file's tags in: a binary property
/// list of strings, each `name` or `name\n<color index>`.
private let tagsAttribute = "com.apple.metadata:_kMDItemUserTags"

/// `roz set <tag> [<tag> ...] -- <file> [<file> ...]`: adds the tags to each file,
/// keeping the tags (and their colors) it already has. A tag the file already
/// has, in any case, is left as it is. Every file must exist before any is
/// tagged. Returns the exit code.
func runSet(tags: [String], files: [String]) -> Int32 {
    // [Case] A tag can't contain a newline, since that separates a tag's name from its color
    if let bad = tags.first(where: { $0.contains("\n") }) {
        printError("set: tag can't contain a newline: \(bad.debugDescription)")
        return 2
    }

    // [Step] Find the files that don't exist; a symlink counts as existing even if its target doesn't
    let missing = files.filter { !fileExists($0) }

    // [Case] If any file is missing, report each one and tag nothing
    if !missing.isEmpty {
        for file in missing {
            printError("set: \(file): No such file or directory")
        }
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

/// Whether something exists at `path`. Doesn't follow a symlink, matching how tags are written.
private func fileExists(_ path: String) -> Bool {
    var info = stat()
    return lstat(path, &info) == 0
}

/// Adds `tags` to the file at `path`, skipping any it already has (ignoring case).
private func addTags(_ tags: [String], to path: String) throws {
    // [Step] Read the file's current tag entries, colors included
    var entries = try readTagEntries(path)

    // [Step] Note the names it already has, lowercased, since tags match without regard to case
    var existing = Set(entries.map { tagName(of: $0).lowercased() })

    // [Step] Append each new tag, without a color, unless the file already has it
    for tag in tags where !existing.contains(tag.lowercased()) {
        entries.append(tag)
        existing.insert(tag.lowercased())
    }

    // [Step] Write the entries back
    try writeTagEntries(entries, to: path)
}

/// The tag name in a raw entry: the part before the `\n<color>`, if there is one.
private func tagName(of entry: String) -> String {
    String(entry.split(separator: "\n", maxSplits: 1, omittingEmptySubsequences: false).first ?? "")
}

/// Reads the raw tag entries of the file at `path`, or `[]` if it has no tags.
/// Doesn't follow a symlink, so a link's own tags are read.
private func readTagEntries(_ path: String) throws -> [String] {
    // [Step] Ask for the attribute's size, which also tells us whether it exists
    let size = getxattr(path, tagsAttribute, nil, 0, 0, XATTR_NOFOLLOW)

    // [Case] If the file has no tags attribute, it has no tags
    if size < 0 && errno == ENOATTR {
        return []
    }

    // [Case] Any other failure, such as a missing file, is an error
    if size < 0 {
        throw posixError()
    }

    // [Step] Read the attribute's bytes
    var data = Data(count: size)
    let read = data.withUnsafeMutableBytes { buffer in
        getxattr(path, tagsAttribute, buffer.baseAddress, size, 0, XATTR_NOFOLLOW)
    }
    if read < 0 {
        // [Case] If the read fails, report why
        throw posixError()
    }

    // [Step] Decode the property list; anything other than a list of strings is treated as no tags
    let plist = try PropertyListSerialization.propertyList(from: data.prefix(read), format: nil)
    return plist as? [String] ?? []
}

/// Writes `entries` as the tags of the file at `path`. Doesn't follow a symlink.
private func writeTagEntries(_ entries: [String], to path: String) throws {
    // [Step] Encode the entries as a binary property list, the format Finder uses
    let data = try PropertyListSerialization.data(fromPropertyList: entries, format: .binary, options: 0)

    // [Step] Write the attribute
    let result = data.withUnsafeBytes { buffer in
        setxattr(path, tagsAttribute, buffer.baseAddress, data.count, 0, XATTR_NOFOLLOW)
    }

    // [Case] If the write fails, report why
    if result != 0 {
        throw posixError()
    }
}

/// An error from a system call, described by the system's message for its `errno`.
private struct SystemError: LocalizedError {
    let errorDescription: String?
}

/// The current `errno` as an error whose description is the system's message,
/// such as "No such file or directory".
private func posixError() -> Error {
    SystemError(errorDescription: String(cString: strerror(errno)))
}
