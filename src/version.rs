//! `roz version`: the version number.

use crate::output::print_line;

/// Roz's version, printed by `roz version` and `roz --version`. CI sets
/// `ROZ_VERSION` to the release's version (or `dev-<commit>`) when it builds,
/// so a local build says `dev`.
pub const VERSION: &str = match option_env!("ROZ_VERSION") {
    Some(version) => version,
    None => "dev",
};

/// `roz version`, `roz --version`: prints the version number, such as `0.1.2`
/// or `dev`. Returns the exit code.
pub fn run_version() -> i32 {
    print_line(VERSION);
    0
}
