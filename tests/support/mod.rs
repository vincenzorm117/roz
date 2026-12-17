//! Helpers shared by the integration tests: a temporary folder to work in, and
//! a way to run the built `roz` binary in it and collect what it printed.

// Each test file uses only some of these helpers.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use roz::foundation::{set_tag_names, tag_names};

/// What one run of the `roz` binary produced.
#[derive(Debug)]
pub struct RunResult {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

impl RunResult {
    /// Standard output split into lines, without the final empty one.
    pub fn lines(&self) -> Vec<String> {
        self.stdout.lines().map(str::to_string).collect()
    }
}

/// Runs `roz` with `arguments` in the folder `directory`, and collects what it printed.
pub fn run_roz(arguments: &[&str], directory: &Path) -> RunResult {
    // [Step] Run the binary Cargo built for these tests, starting in `directory`
    let output = Command::new(env!("CARGO_BIN_EXE_roz"))
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("couldn't run roz");

    // [Step] Keep its exit code and both output streams as text
    RunResult {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// A temporary folder that's deleted when the test is done with it.
pub struct Sandbox {
    pub path: PathBuf,
}

/// Counts the sandboxes made by this test process, so each gets its own name.
static SANDBOX_COUNT: AtomicUsize = AtomicUsize::new(0);

impl Sandbox {
    /// Makes a new, empty folder in the temporary directory.
    pub fn new() -> Sandbox {
        // [Step] Name it after this process, a counter and the time, so no two tests share one
        let count = SANDBOX_COUNT.fetch_add(1, Ordering::SeqCst);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let path =
            std::env::temp_dir().join(format!("roz-tests-{}-{count}-{nanos}", std::process::id()));

        // [Step] Make it, resolving symlinks such as /var → /private/var
        fs::create_dir_all(&path).unwrap();
        Sandbox {
            path: path.canonicalize().unwrap(),
        }
    }

    /// The path of `path` inside the sandbox.
    pub fn at(&self, path: &str) -> PathBuf {
        self.path.join(path)
    }

    /// Creates an empty file at `path`, with its parent folders, and gives it `tags`.
    pub fn file(&self, path: &str, tags: &[&str]) -> PathBuf {
        self.file_with_size(path, 0, tags)
    }

    /// Creates a file of `size` zero bytes at `path`, with its parent folders, and gives it `tags`.
    pub fn file_with_size(&self, path: &str, size: usize, tags: &[&str]) -> PathBuf {
        // [Step] Make the parent folders, then the file
        let file = self.at(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, vec![0u8; size]).unwrap();

        // [Case] If tags were given, set them
        if !tags.is_empty() {
            set_tags(&file, tags);
        }
        file
    }

    /// Creates a folder at `path`, with its parents, and gives it `tags`.
    pub fn folder(&self, path: &str, tags: &[&str]) -> PathBuf {
        // [Step] Make the folder
        let folder = self.at(path);
        fs::create_dir_all(&folder).unwrap();

        // [Case] If tags were given, set them
        if !tags.is_empty() {
            set_tags(&folder, tags);
        }
        folder
    }

    /// Creates a symlink at `path` that points to `target`, both inside the sandbox.
    pub fn symlink(&self, path: &str, target: &str) {
        std::os::unix::fs::symlink(self.at(target), self.at(path)).unwrap();
    }

    /// Runs `roz` with `arguments` inside the sandbox.
    pub fn roz(&self, arguments: &[&str]) -> RunResult {
        run_roz(arguments, &self.path)
    }

    /// The Finder tags of `path` inside the sandbox.
    pub fn tags(&self, path: &str) -> Vec<String> {
        tag_names(&self.at(path)).unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        // [Step] Make every folder writable again, so one a test locked can be deleted
        let _ = Command::new("chmod")
            .args(["-R", "u+rwx"])
            .arg(&self.path)
            .status();

        // [Step] Delete the folder and everything in it
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Sets the Finder tags of `path`, replacing any it had.
pub fn set_tags(path: &Path, tags: &[&str]) {
    let tags: Vec<String> = tags.iter().map(|tag| tag.to_string()).collect();
    set_tag_names(path, &tags).unwrap();
}
