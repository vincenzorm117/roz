//! `roz set`: add tags to files.

use std::path::Path;

use crate::entries::lowercased;
use crate::foundation::{FoundationError, set_tag_names, tag_names};
use crate::output::print_error;

/// `roz set <file> [<file> ...] -- <tag> [<tag> ...]`: adds the tags to each file,
/// keeping the tags (and their colors) it already has. A tag the file already
/// has, in any case, is left as it is. Every file must exist before any is
/// tagged. A symlink's target is tagged. Returns the exit code.
pub fn run_set(tags: &[String], files: &[String]) -> i32 {
    // [Case] A tag can't contain a newline, since that separates a tag's name from its color
    if let Some(bad) = tags.iter().find(|tag| tag.contains('\n')) {
        print_error(&format!("set: tag can't contain a newline: {bad:?}"));
        return 2;
    }

    // [Case] If any file is missing, tag nothing (each missing file was already reported)
    if !all_files_exist(files, "set") {
        return 1;
    }

    let mut exit_code = 0;

    // [Step] Tag each file, carrying on past failures so one bad file doesn't stop the rest
    for file in files {
        if let Err(error) = add_tags(tags, Path::new(file)) {
            // [Case] If the file can't be tagged, report it and remember the failure
            print_error(&format!("set: {file}: {}", error.description));
            exit_code = 1;
        }
    }

    // [Step] Exit with 1 if any file couldn't be tagged, otherwise 0
    exit_code
}

/// Adds `tags` to the file at `path`, skipping any it already has (ignoring case).
/// The colors of the tags the file already had are kept.
fn add_tags(tags: &[String], path: &Path) -> Result<(), FoundationError> {
    // [Step] Read the file's current tag names
    let mut names = tag_names(path)?;

    // [Step] Note the names it already has, lowercased, since tags match without regard to case
    let mut existing = lowercased(&names);

    // [Step] Append each new tag unless the file already has it
    for tag in tags {
        if existing.insert(tag.to_lowercase()) {
            // [Case] The file doesn't have this tag yet: add it
            names.push(tag.clone());
        }
    }

    // [Step] Write the names back
    set_tag_names(path, &names)
}

/// Whether every file in `files` exists, reporting each one that doesn't as
/// `roz: <command>: <file>: No such file or directory`. A symlink is followed,
/// so a broken one counts as missing.
pub fn all_files_exist(files: &[String], command: &str) -> bool {
    // [Step] Find the files that don't exist
    let missing: Vec<&String> = files
        .iter()
        .filter(|file| !Path::new(file).exists())
        .collect();

    // [Step] Report each missing file
    for file in &missing {
        print_error(&format!("{command}: {file}: No such file or directory"));
    }

    missing.is_empty()
}
