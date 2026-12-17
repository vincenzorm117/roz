# Agent guidelines for roz

## Code comments

Comment the logic of every function with tagged `//` comments, so the code can be read as a list of steps and cases. Put each comment on its own line, directly above the code it describes, and write it as a short sentence saying what that code does and why.

### Tags

Use only these two tags:

| Tag | Use it for |
|-----|------------|
| `// [Step]` | One step in the function's flow, including loops (say what the loop goes through). |
| `// [Case]` | A branch: an `if`/`else`, a `let`-`else`, a `match` arm, or an early return. Say when the branch runs and what it does. Nested branches are also `[Case]`. |

Don't use any other tags.

### Example

```rust
pub fn run_list(tags: &[String]) -> i32 {
    // [Case] If no tags were given, print usage and exit with a usage error
    if tags.is_empty() {
        print_error("ls: no tags given (usage: roz ls <tag> [<tag> ...])");
        return 2;
    }

    // [Step] Read the current directory's entries, with their tag names
    let entries = match list_directory(&directory, false) {
        Ok(entries) => entries,
        Err(error) => {
            // [Case] If the directory can't be read, report it and exit with an error
            print_error(&format!("ls: {}: {}", directory.display(), error.description));
            return 1;
        }
    };

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case
    let wanted = lowercased(tags);

    // [Step] Check each entry's tags against the wanted tags
    for entry in entries {
        // [Case] If the entry has every wanted tag, keep it
        // ...
    }

    // [Step] Print the matching names in Finder's sort order
    // ...
}
```

### Rules

- Every function body gets these comments, except one-line helpers whose name already says everything.
- Describe the *intent* (what and why), not the syntax. `// [Step] Skip hidden files, as ls does` is useful; `// [Step] Call list_directory` isn't.
- When you change code, update its comments in the same change so they never go stale.
- Doc comments (`///`) on types and functions are still fine and don't need a tag.
