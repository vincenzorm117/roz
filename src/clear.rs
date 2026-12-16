//! `roz clear`: remove every tag from files.

use std::path::Path;

use crate::foundation::set_tag_names;
use crate::output::print_error;
use crate::set::all_files_exist;

/// `roz clear <file> [<file> ...]`: removes every tag from each file. Every
/// file must exist before any is cleared. A symlink's target is cleared.
/// Returns the exit code.
pub fn run_clear(files: &[String]) -> i32 {
    // [Case] If any file is missing, clear nothing (each missing file was already reported)
    if !all_files_exist(files, "clear") {
        return 1;
    }

    let mut exit_code = 0;

    // [Step] Clear each file, carrying on past failures so one bad file doesn't stop the rest
    for file in files {
        if let Err(error) = set_tag_names(Path::new(file), &[]) {
            // [Case] If the file's tags can't be cleared, report it and remember the failure
            print_error(&format!("clear: {file}: {}", error.description));
            exit_code = 1;
        }
    }

    // [Step] Exit with 1 if any file couldn't be cleared, otherwise 0
    exit_code
}
