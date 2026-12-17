//! The `-d`/`--dir` option: working in another directory.

use crate::args::Invocation;
use crate::foundation::{expand_tilde, strerror};
use crate::output::print_error;

/// Changes the working directory into the `-d` directory, if one was given.
/// Returns `false` after printing an error if it can't be entered.
pub fn enter_directory(invocation: &Invocation) -> bool {
    // [Case] If no `-d` directory was given, Roz is already in the right directory
    let Some(directory) = &invocation.directory else {
        return true;
    };

    // [Step] Expand a leading `~`, which the shell doesn't do in the `--dir=~/x` form
    let path = expand_tilde(directory);

    // [Case] If the directory doesn't exist, isn't a directory, or can't be entered, report why
    if let Err(error) = std::env::set_current_dir(&path) {
        let reason = error
            .raw_os_error()
            .map_or_else(|| error.to_string(), strerror);
        print_error(&format!("-d {directory}: {reason}"));
        return false;
    }

    true
}
