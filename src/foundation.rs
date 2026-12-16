//! Safe wrappers around the Foundation calls Roz needs: Finder's sort order,
//! directory listings with Finder's hidden-file rules, and Finder tags. This
//! is the only module that talks to Objective-C.

use std::cmp::Ordering;
use std::ffi::CStr;
use std::path::{Path, PathBuf};

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_foundation::{
    NSArray, NSComparisonResult, NSDictionary, NSDirectoryEnumerationOptions, NSError,
    NSFileManager, NSNumber, NSPOSIXErrorDomain, NSString, NSURL, NSURLFileSizeKey,
    NSURLIsDirectoryKey, NSURLIsPackageKey, NSURLIsSymbolicLinkKey, NSURLResourceKey,
    NSURLTagNamesKey, NSUnderlyingErrorKey,
};

/// An error Foundation reported, kept as the text Roz prints for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundationError {
    /// Foundation's full description of the error, such as
    /// `The file “x” couldn’t be opened because there is no such file.`
    pub description: String,

    /// The code of the POSIX error underneath, such as `EACCES`, when there is one.
    pub posix_code: Option<i32>,
}

impl FoundationError {
    /// Keeps what Roz needs from a Foundation error.
    fn from_ns(error: &NSError) -> Self {
        FoundationError {
            description: error.localizedDescription().to_string(),
            posix_code: underlying_posix_code(error),
        }
    }

    /// The system's short reason for the error, such as `Permission denied`,
    /// when it wraps a POSIX error; otherwise its full description.
    pub fn system_reason(&self) -> String {
        match self.posix_code {
            // [Case] If a POSIX error is underneath, use the system's message for its code
            Some(code) => strerror(code),
            // [Case] Otherwise, fall back to the full description
            None => self.description.clone(),
        }
    }
}

/// The code of the POSIX error under `error`, if its underlying error is one.
fn underlying_posix_code(error: &NSError) -> Option<i32> {
    // SAFETY: these statics are constant NSStrings that Foundation defines and never frees.
    let (underlying_key, posix_domain) = unsafe { (NSUnderlyingErrorKey, NSPOSIXErrorDomain) };

    // [Step] Find the underlying error, if there's one
    let underlying = error
        .userInfo()
        .objectForKey(underlying_key)?
        .downcast::<NSError>()
        .ok()?;

    // [Case] If it's a POSIX error, its code is the errno value
    if underlying.domain().to_string() == posix_domain.to_string() {
        return i32::try_from(underlying.code()).ok();
    }

    // [Case] Otherwise, there's no POSIX code
    None
}

/// The system's message for the errno value `code`, such as `No such file or directory`.
pub fn strerror(code: i32) -> String {
    // SAFETY: strerror returns a pointer to a NUL-terminated message that stays valid until the next call, and it's copied at once.
    unsafe { CStr::from_ptr(libc::strerror(code)) }
        .to_string_lossy()
        .into_owned()
}

/// Expands a leading `~` or `~user` in `path` to that home folder, as the shell
/// does; the shell doesn't do it in a form like `--dir=~/x`.
pub fn expand_tilde(path: &str) -> PathBuf {
    autoreleasepool(|_| {
        PathBuf::from(
            NSString::from_str(path)
                .stringByExpandingTildeInPath()
                .to_string(),
        )
    })
}

/// An entry of a directory, with the details Roz reads for every entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    /// The entry's name, without its folder.
    pub name: String,

    /// The entry's Finder tag names, in the order Finder keeps them.
    pub tags: Vec<String>,

    /// Whether the entry is a directory, packages and symlinked folders included.
    pub is_directory: bool,

    /// Whether the entry is a symlink.
    pub is_symlink: bool,

    /// Whether the entry is a package, such as an `.app`.
    pub is_package: bool,

    /// The entry's size in bytes, or 0 when Foundation reports none (as for a folder).
    pub size: u64,
}

/// One entry of a listing: its details, or its name and why they couldn't be read.
pub type EntryResult = Result<DirEntry, (String, FoundationError)>;

/// Lists the directory at `path`, reading each entry's tags, kind and size.
/// Hidden entries (dotfiles and files Finder hides) are skipped unless
/// `include_hidden`. Returns `Err` if the directory can't be listed; otherwise
/// one result per entry, which is `Err` with the entry's name when that entry's
/// details can't be read. Entries come in no particular order.
pub fn list_directory(
    path: &Path,
    include_hidden: bool,
) -> Result<Vec<EntryResult>, FoundationError> {
    autoreleasepool(|_| {
        // [Step] Name the details to prefetch with the listing, so each entry costs no extra lookups
        let keys = entry_keys();

        // [Step] Skip hidden entries unless asked not to, using Finder's own rules for what's hidden
        let options = if include_hidden {
            NSDirectoryEnumerationOptions::empty()
        } else {
            NSDirectoryEnumerationOptions::SkipsHiddenFiles
        };

        // [Step] List the directory
        let url = file_url(path);
        let urls = NSFileManager::defaultManager()
            .contentsOfDirectoryAtURL_includingPropertiesForKeys_options_error(
                &url,
                Some(&keys),
                options,
            )
            .map_err(|error| FoundationError::from_ns(&error))?;

        // [Step] Read each entry's details, keeping a failure next to the entry's name
        Ok(urls.iter().map(|child| read_entry(&child, &keys)).collect())
    })
}

/// The resource keys `list_directory` reads for every entry.
fn entry_keys() -> Retained<NSArray<NSURLResourceKey>> {
    // SAFETY: these statics are constant NSString keys that Foundation defines and never frees.
    let keys: [&NSURLResourceKey; 5] = unsafe {
        [
            NSURLTagNamesKey,       // Finder tag names
            NSURLIsDirectoryKey, // Whether the entry is a directory, packages and symlinked folders included
            NSURLIsSymbolicLinkKey, // Whether the entry is a symlink
            NSURLIsPackageKey,   // Whether the entry is a package, such as an `.app`
            NSURLFileSizeKey,    // The entry's size in bytes
        ]
    };
    NSArray::from_slice(&keys)
}

/// Reads the details of the entry at `url`, or the error that stopped it with the entry's name.
fn read_entry(url: &NSURL, keys: &NSArray<NSURLResourceKey>) -> EntryResult {
    // [Step] Take the entry's name from the last part of its URL
    let name = url
        .lastPathComponent()
        .map(|name| name.to_string())
        .unwrap_or_default();

    // [Step] Read the prefetched details
    let values = match url.resourceValuesForKeys_error(keys) {
        Ok(values) => values,
        // [Case] If they can't be read, hand back the name with the reason
        Err(error) => return Err((name, FoundationError::from_ns(&error))),
    };

    // SAFETY: these statics are constant NSString keys that Foundation defines and never frees.
    let (tags_key, directory_key, symlink_key, package_key, size_key) = unsafe {
        (
            NSURLTagNamesKey,
            NSURLIsDirectoryKey,
            NSURLIsSymbolicLinkKey,
            NSURLIsPackageKey,
            NSURLFileSizeKey,
        )
    };

    // [Step] Turn each value into its Rust type; a missing value means no tags, false or 0
    Ok(DirEntry {
        tags: string_array(&values, tags_key),
        is_directory: number(&values, directory_key).is_some_and(|n| n.boolValue()),
        is_symlink: number(&values, symlink_key).is_some_and(|n| n.boolValue()),
        is_package: number(&values, package_key).is_some_and(|n| n.boolValue()),
        size: number(&values, size_key).map_or(0, |n| n.as_u64()),
        name,
    })
}

/// The array of strings stored under `key`, or an empty list when there's none.
fn string_array(
    values: &NSDictionary<NSURLResourceKey, AnyObject>,
    key: &NSURLResourceKey,
) -> Vec<String> {
    // [Case] If there's no array under the key, as for an entry without tags, there are no strings
    let Some(array) = values
        .objectForKey(key)
        .and_then(|value| value.downcast::<NSArray>().ok())
    else {
        return Vec::new();
    };

    // [Step] Keep each element that's a string
    array
        .iter()
        .filter_map(|item| item.downcast::<NSString>().ok())
        .map(|string| string.to_string())
        .collect()
}

/// The number stored under `key`, if there is one.
fn number(
    values: &NSDictionary<NSURLResourceKey, AnyObject>,
    key: &NSURLResourceKey,
) -> Option<Retained<NSNumber>> {
    values
        .objectForKey(key)
        .and_then(|value| value.downcast::<NSNumber>().ok())
}

/// Reads the Finder tag names of the file at `path`. A symlink's target is read.
pub fn tag_names(path: &Path) -> Result<Vec<String>, FoundationError> {
    autoreleasepool(|_| {
        // SAFETY: this static is a constant NSString key that Foundation defines and never frees.
        let key = unsafe { NSURLTagNamesKey };

        // [Step] Read just the tag names, from a fresh URL so no earlier value is cached
        let values = file_url(path)
            .resourceValuesForKeys_error(&NSArray::from_slice(&[key]))
            .map_err(|error| FoundationError::from_ns(&error))?;

        // [Step] Turn them into strings; a file without tags has none
        Ok(string_array(&values, key))
    })
}

/// Replaces the Finder tags of the file at `path` with `tags`. A symlink's
/// target is changed. A tag Finder already knows, such as `Red`, gets
/// Finder's color for it, and tags the file keeps keep their colors.
pub fn set_tag_names(path: &Path, tags: &[String]) -> Result<(), FoundationError> {
    autoreleasepool(|_| {
        // [Step] Build the new list of names as an array of strings
        let names: Vec<Retained<NSString>> =
            tags.iter().map(|tag| NSString::from_str(tag)).collect();
        let array = NSArray::from_retained_slice(&names);
        let value: &AnyObject = &array;

        // [Step] Write it as the file's tag names
        // SAFETY: NSURLTagNamesKey is a constant key, and its value must be an array of strings, which `value` is.
        unsafe { file_url(path).setResourceValue_forKey_error(Some(value), NSURLTagNamesKey) }
            .map_err(|error| FoundationError::from_ns(&error))
    })
}

/// A file URL for `path`, relative to the current directory unless it's absolute.
fn file_url(path: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()))
}

/// Compares `a` and `b` in Finder's sort order (`file2` before `file10`), using
/// `localizedStandardCompare:` as Finder does. Use it with `sort_by`.
pub fn finder_order(a: &str, b: &str) -> Ordering {
    // [Step] Hand both names to Foundation and turn its answer into an `Ordering`
    let result = NSString::from_str(a).localizedStandardCompare(&NSString::from_str(b));
    match result {
        // [Case] `a` sorts first
        NSComparisonResult::Ascending => Ordering::Less,
        // [Case] `a` sorts last
        NSComparisonResult::Descending => Ordering::Greater,
        // [Case] Finder sees no difference between them
        _ => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// A fresh, empty temporary folder for one test, with symlinks such as /var → /private/var resolved.
    fn temp_folder(name: &str) -> PathBuf {
        // [Step] Name it after the test and this process, so parallel runs don't collide
        let folder = std::env::temp_dir().join(format!("roz-unit-{name}-{}", std::process::id()));

        // [Step] Start empty, even if an earlier run left it behind
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder.canonicalize().unwrap()
    }

    /// Lists `folder` and returns its entries sorted by name, failing the test on any error.
    fn entries(folder: &Path, include_hidden: bool) -> Vec<DirEntry> {
        // [Step] List the folder, expecting every entry to be readable
        let mut entries: Vec<DirEntry> = list_directory(folder, include_hidden)
            .unwrap()
            .into_iter()
            .map(|entry| entry.unwrap())
            .collect();

        // [Step] Sort by name, since the listing has no order of its own
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        entries
    }

    #[test]
    fn list_directory_reads_kind_and_size() {
        // [Step] Make a 5-byte file, a folder, a package and a symlink to the folder
        let folder = temp_folder("kind");
        fs::write(folder.join("file"), "hello").unwrap();
        fs::create_dir(folder.join("Dir")).unwrap();
        fs::create_dir(folder.join("Thing.app")).unwrap();
        std::os::unix::fs::symlink(folder.join("Dir"), folder.join("link")).unwrap();

        // [Step] Expect each entry's kind, and the file's size
        let found = entries(&folder, false);
        let summary: Vec<(&str, bool, bool, bool, u64)> = found
            .iter()
            .map(|e| {
                (
                    e.name.as_str(),
                    e.is_directory,
                    e.is_symlink,
                    e.is_package,
                    e.size,
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                ("Dir", true, false, false, 0),
                ("Thing.app", true, false, true, 0),
                ("file", false, false, false, 5),
                ("link", false, true, false, summary[3].4),
            ]
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn list_directory_skips_hidden_entries_unless_asked() {
        // [Step] Make a hidden and a visible file
        let folder = temp_folder("hidden");
        fs::write(folder.join(".secret"), "").unwrap();
        fs::write(folder.join("visible"), "").unwrap();

        // [Step] Expect the hidden one only when hidden entries are included
        let names = |include_hidden| -> Vec<String> {
            entries(&folder, include_hidden)
                .into_iter()
                .map(|e| e.name)
                .collect()
        };
        assert_eq!(names(false), ["visible"]);
        assert_eq!(names(true), [".secret", "visible"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn set_tag_names_round_trips_through_tag_names() {
        // [Step] Make an untagged file, and expect it to have no tags
        let folder = temp_folder("tags");
        let file = folder.join("file");
        fs::write(&file, "").unwrap();
        assert_eq!(tag_names(&file).unwrap(), Vec::<String>::new());

        // [Step] Tag it, and expect the tags back in the same order
        let tags = vec!["Work".to_string(), "Needs review".to_string()];
        set_tag_names(&file, &tags).unwrap();
        assert_eq!(tag_names(&file).unwrap(), tags);

        // [Step] Expect the listing to see the same tags
        assert_eq!(entries(&folder, false)[0].tags, tags);

        // [Step] Clear them, and expect none left
        set_tag_names(&file, &[]).unwrap();
        assert_eq!(tag_names(&file).unwrap(), Vec::<String>::new());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn tag_names_follows_a_symlink() {
        // [Step] Make a file and a link to it, and tag the file through the link
        let folder = temp_folder("symlink");
        fs::write(folder.join("target"), "").unwrap();
        std::os::unix::fs::symlink(folder.join("target"), folder.join("link")).unwrap();
        set_tag_names(&folder.join("link"), &["Work".to_string()]).unwrap();

        // [Step] Expect the target itself to have the tag
        assert_eq!(tag_names(&folder.join("target")).unwrap(), ["Work"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn tag_names_reports_a_missing_file() {
        // [Step] Expect an error for a file that doesn't exist
        assert!(tag_names(Path::new("/no/such/file")).is_err());
    }

    #[test]
    fn expand_tilde_expands_only_a_leading_tilde() {
        // [Step] Expect `~` to become the home folder, and paths without a leading `~` to stay as they are
        let home = std::env::var("HOME").unwrap();
        assert_eq!(expand_tilde("~"), PathBuf::from(&home));
        assert_eq!(expand_tilde("~/x"), PathBuf::from(format!("{home}/x")));
        assert_eq!(expand_tilde("a/~"), PathBuf::from("a/~"));
    }

    #[test]
    fn system_reason_uses_the_posix_message() {
        // [Step] Fail to list a folder that doesn't exist, and expect the short POSIX reason
        let error = list_directory(Path::new("/no/such/folder"), false).unwrap_err();
        assert_eq!(error.posix_code, Some(libc::ENOENT));
        assert_eq!(error.system_reason(), "No such file or directory");
    }

    #[test]
    fn list_directory_reports_a_missing_folder() {
        // [Step] Expect an error for a folder that doesn't exist
        assert!(list_directory(Path::new("/no/such/folder"), false).is_err());
    }

    #[test]
    fn finder_order_sorts_numbers_by_value() {
        // [Step] Sort names that a plain string sort would put out of order
        let mut names = vec!["file10", "file2", "File1", "file20"];
        names.sort_by(|a, b| finder_order(a, b));
        assert_eq!(names, ["File1", "file2", "file10", "file20"]);
    }

    #[test]
    fn finder_order_is_a_strict_order() {
        // [Step] Expect equal names to compare equal, and different names in one direction only
        assert_eq!(finder_order("a", "a"), Ordering::Equal);
        assert_eq!(finder_order("a", "b"), Ordering::Less);
        assert_eq!(finder_order("b", "a"), Ordering::Greater);
    }
}
