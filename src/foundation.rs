//! Safe wrappers around the Foundation calls Roz needs: Finder's sort order,
//! directory listings with Finder's hidden-file rules, and Finder tags. This
//! is the only module that talks to Objective-C.

use std::cmp::Ordering;

use objc2_foundation::{NSComparisonResult, NSString};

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
