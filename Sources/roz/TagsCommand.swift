import Foundation

/// `roz tags`: prints every tag used by the entries of the current directory,
/// with the number of entries that have it, most used first. Tags that differ
/// only in case are counted as one, as in Finder, and shown with the spelling
/// of the first entry (in Finder's order) that has them. Hidden entries are
/// skipped. Returns the exit code.
func runTags() -> Int32 {
    // [Case] If the directory can't be read, exit with an error (the problem was already reported)
    guard let (entries, failed) = readTaggedEntries(for: "tags") else {
        return 1
    }

    // [Step] Count the entries with each tag, keyed by its lowercased name, keeping the first spelling seen
    var counts: [String: (name: String, count: Int)] = [:]
    for entry in entries {
        // [Step] Go through the entry's tags, noting which it has already counted
        var counted = Set<String>()
        for tag in entry.tags {
            let key = tag.lowercased()

            // [Case] If the entry has this tag twice in different cases, count it only once
            guard counted.insert(key).inserted else {
                continue
            }

            // [Step] Add one to the tag's count, starting it with this spelling if it's new
            counts[key, default: (tag, 0)].count += 1
        }
    }

    // [Step] Sort by count, most used first, then by name in Finder's order
    let sorted = counts.values.sorted {
        $0.count != $1.count ? $0.count > $1.count : finderOrder($0.name, $1.name)
    }

    // [Step] Print each tag, then its count
    printColumns(sorted.map { ($0.name, String($0.count)) })

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    return failed ? 1 : 0
}
