//! Roz: work with Finder tags from the terminal.
//!
//! The library holds every command and helper, so the binary in `main.rs` and
//! the tests in `tests/` share the same code.

pub mod args;
pub mod clear;
pub mod directory;
pub mod entries;
pub mod find;
pub mod foundation;
pub mod help;
pub mod list;
pub mod output;
pub mod remove;
pub mod search;
pub mod set;
pub mod spotlight;
pub mod tags;
pub mod version;
