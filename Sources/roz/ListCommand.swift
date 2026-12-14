import Foundation

/// `roz ls <tag> [<tag> ...]`: prints the entries of the current directory
/// that have every given Finder tag. Tag names match without regard to case,
/// as in Finder. Hidden entries are skipped. Returns the exit code.
func runList(tags: [String]) -> Int32 {
    guard !tags.isEmpty else {
        printError("ls: no tags given (usage: roz ls <tag> [<tag> ...])")
        return 2
    }

    let directory = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
    let entries: [URL]
    do {
        entries = try FileManager.default.contentsOfDirectory(
            at: directory,
            includingPropertiesForKeys: [.tagNamesKey],
            options: [.skipsHiddenFiles]
        )
    } catch {
        printError("ls: \(directory.path): \(error.localizedDescription)")
        return 1
    }

    let wanted = Set(tags.map { $0.lowercased() })
    var exitCode: Int32 = 0
    var matches: [String] = []

    for entry in entries {
        let entryTags: [String]
        do {
            entryTags = try entry.resourceValues(forKeys: [.tagNamesKey]).tagNames ?? []
        } catch {
            printError("ls: \(entry.lastPathComponent): \(error.localizedDescription)")
            exitCode = 1
            continue
        }
        if wanted.isSubset(of: Set(entryTags.map { $0.lowercased() })) {
            matches.append(entry.lastPathComponent)
        }
    }

    for name in matches.sorted(by: { $0.localizedStandardCompare($1) == .orderedAscending }) {
        print(name)
    }
    return exitCode
}

func printError(_ message: String) {
    FileHandle.standardError.write(Data("roz: \(message)\n".utf8))
}
