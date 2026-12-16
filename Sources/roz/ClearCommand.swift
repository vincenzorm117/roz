import Foundation

/// `roz clear <file> [<file> ...]`: removes every tag from each file. Every
/// file must exist before any is cleared. A symlink's target is cleared.
/// Returns the exit code.
func runClear(files: [String]) -> Int32 {
    // [Case] If any file is missing, clear nothing (each missing file was already reported)
    if !allFilesExist(files, for: "clear") {
        return 1
    }

    var exitCode: Int32 = 0

    // [Step] Clear each file, carrying on past failures so one bad file doesn't stop the rest
    for file in files {
        do {
            try (URL(fileURLWithPath: file) as NSURL).setResourceValue([String](), forKey: .tagNamesKey)
        } catch {
            // [Case] If the file's tags can't be cleared, report it and remember the failure
            printError("clear: \(file): \(error.localizedDescription)")
            exitCode = 1
        }
    }

    // [Step] Exit with 1 if any file couldn't be cleared, otherwise 0
    return exitCode
}
