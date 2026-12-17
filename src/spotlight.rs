//! A safe wrapper around Spotlight's MDQuery API in CoreServices, the search
//! `mdfind` does. This is the only module that talks to CoreServices.

use std::ffi::c_void;
use std::path::Path;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSString};

/// `kMDQuerySynchronous`: run the query to the end before `MDQueryExecute` returns.
const MD_QUERY_SYNCHRONOUS: usize = 1;

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn MDQueryCreate(
        allocator: *const c_void,
        query_string: *const c_void,
        value_list_attrs: *const c_void,
        sorting_attrs: *const c_void,
    ) -> *mut c_void;
    fn MDQuerySetSearchScope(query: *mut c_void, scope_directories: *const c_void, options: u32);
    fn MDQueryExecute(query: *mut c_void, option_flags: usize) -> u8;
    fn MDQueryGetResultCount(query: *mut c_void) -> isize;
    fn MDQueryGetResultAtIndex(query: *mut c_void, index: isize) -> *const c_void;
    fn MDItemCopyAttribute(item: *const c_void, name: *const c_void) -> *mut c_void;
    static kMDItemPath: *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: *const c_void);
}

/// Why a Spotlight search couldn't run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotlightError {
    /// Spotlight couldn't make sense of the query string.
    BadQuery,

    /// The query was fine but the search didn't run, as when Spotlight is turned off.
    SearchFailed,
}

/// An `MDQueryRef`, released when dropped.
struct Query(*mut c_void);

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: the pointer came from MDQueryCreate, which returned it retained, and is released once.
        unsafe { CFRelease(self.0) }
    }
}

/// Runs the Spotlight `query` (such as `kMDItemUserTags == "work"c`) to the end
/// and returns the path of every item it found, in Spotlight's order. With a
/// `scope`, only that folder and the folders inside it are searched, as with
/// `mdfind -onlyin`.
pub fn spotlight_search(query: &str, scope: Option<&Path>) -> Result<Vec<String>, SpotlightError> {
    autoreleasepool(|_| {
        // [Step] Hand the query to Spotlight; an NSString is also a CFString
        let query_string = NSString::from_str(query);
        // SAFETY: the query string is a valid CFString for the whole call, and the other arguments may be null.
        let raw = unsafe {
            MDQueryCreate(
                std::ptr::null(),
                Retained::as_ptr(&query_string).cast(),
                std::ptr::null(),
                std::ptr::null(),
            )
        };

        // [Case] If Spotlight can't parse the query, it makes no query object
        if raw.is_null() {
            return Err(SpotlightError::BadQuery);
        }
        let query = Query(raw);

        // [Case] With a scope, search only below that folder
        if let Some(scope) = scope {
            let folders =
                NSArray::from_retained_slice(&[NSString::from_str(&scope.to_string_lossy())]);
            // SAFETY: the query is valid, and an NSArray of NSStrings is also a CFArray of CFStrings.
            unsafe { MDQuerySetSearchScope(query.0, Retained::as_ptr(&folders).cast(), 0) };
        }

        // [Case] If the search can't run, as when Spotlight is turned off, say so
        // SAFETY: the query is valid until `query` is dropped.
        if unsafe { MDQueryExecute(query.0, MD_QUERY_SYNCHRONOUS) } == 0 {
            return Err(SpotlightError::SearchFailed);
        }

        // [Step] Read each result's path
        // SAFETY: the query is valid and has finished running.
        let count = unsafe { MDQueryGetResultCount(query.0) };
        let mut paths = Vec::new();
        for index in 0..count {
            // [Case] If a result has no item or no path, as when it was deleted mid-search, skip it
            if let Some(path) = result_path(&query, index) {
                paths.push(path);
            }
        }
        Ok(paths)
    })
}

/// The path of the query's result at `index`, if it still has one.
fn result_path(query: &Query, index: isize) -> Option<String> {
    // [Step] Get the result's MDItem, which the query keeps alive
    // SAFETY: the query is valid and `index` is below its result count.
    let item = unsafe { MDQueryGetResultAtIndex(query.0, index) };

    // [Case] A missing item has no path
    if item.is_null() {
        return None;
    }

    // [Step] Copy its path attribute, which Roz now owns
    // SAFETY: the item is a valid MDItem and kMDItemPath is a constant CFString.
    let value = unsafe { MDItemCopyAttribute(item, kMDItemPath) };
    // SAFETY: the value is a retained CF object (or null), and CF objects are Objective-C objects.
    let value: Retained<AnyObject> = unsafe { Retained::from_raw(value.cast()) }?;

    // [Step] Keep it only if it's a string, as a path should be
    value
        .downcast::<NSString>()
        .ok()
        .map(|path| path.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_spotlight_cannot_read_is_a_bad_query() {
        // [Step] Expect a comparison with no value to be refused before any search runs
        assert_eq!(
            spotlight_search("kMDItemUserTags ==", None),
            Err(SpotlightError::BadQuery)
        );
    }
}
