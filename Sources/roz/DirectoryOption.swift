import Foundation

/// Changes the working directory into the `-d` directory, if one was given.
/// Returns `false` after printing an error if it can't be entered.
func enterDirectory(_ invocation: Invocation) -> Bool {
    // [Case] If no `-d` directory was given, Roz is already in the right directory
    guard invocation.directoryWasGiven else {
        return true
    }

    // [Step] Expand a leading `~`, which the shell doesn't do in the `--dir=~/x` form
    let path = (invocation.directory as NSString).expandingTildeInPath

    // [Case] If the directory doesn't exist, isn't a directory, or can't be entered, report why
    if chdir(path) != 0 {
        let reason = String(cString: strerror(errno))
        printError("-d \(invocation.directory): \(reason)")
        return false
    }

    return true
}
