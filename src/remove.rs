//! `roz rm`: remove tags from files.

use std::path::Path;

use crate::entries::lowercased;
use crate::foundation::{FoundationError, set_tag_names, tag_names};
use crate::output::print_error;
use crate::set::all_files_exist;

/// `roz rm <file> [<file> ...] -- <tag> [<tag> ...]`: removes the tags from each
/// file, keeping its other tags (and their colors). Tags match without regard
/// to case, and a tag the file doesn't have is ignored. Every file must exist
/// before any is changed. A symlink's target is changed. Returns the exit code.
pub fn run_remove(tags: &[String], files: &[String]) -> i32 {
    // [Case] If any file is missing, change nothing (each missing file was already reported)
    if !all_files_exist(files, "rm") {
        return 1;
    }

    let mut exit_code = 0;

    // [Step] Remove the tags from each file, carrying on past failures so one bad file doesn't stop the rest
    for file in files {
        if let Err(error) = remove_tags(tags, Path::new(file)) {
            // [Case] If the file can't be changed, report it and remember the failure
            print_error(&format!("rm: {file}: {}", error.description));
            exit_code = 1;
        }
    }

    // [Step] Exit with 1 if any file couldn't be changed, otherwise 0
    exit_code
}

/// Removes `tags` from the file at `path`, ignoring case.
fn remove_tags(tags: &[String], path: &Path) -> Result<(), FoundationError> {
    // [Step] Read the file's current tag names
    let names = tag_names(path)?;

    // [Step] Lowercase the tags to remove, since tags match without regard to case
    let unwanted = lowercased(tags);

    // [Step] Keep the names that aren't being removed
    let kept: Vec<String> = names
        .iter()
        .filter(|name| !unwanted.contains(&name.to_lowercase()))
        .cloned()
        .collect();

    // [Case] If the file has none of the tags, leave it untouched
    if kept.len() == names.len() {
        return Ok(());
    }

    // [Step] Write the remaining names back
    set_tag_names(path, &kept)
}
