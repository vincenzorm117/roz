# Roz

Roz is a command-line tool for macOS, written in Swift, for working with Finder tags from the terminal.

Finder tags are a handy way to organize files, but they're mostly hidden from the command line. Roz brings them to the terminal: it lists files and folders together with their tags, searches a whole folder tree by tag, and adds and removes tags without opening Finder.

```
$ roz -t
budget.xlsx  Work, Urgent
notes.txt    Personal
Projects     Work
report.pdf   Work, Urgent
```

## Requirements

- macOS 13 (Ventura) or later, on Apple silicon or Intel.
- To build from source: Xcode 16 or later, or the matching Command Line Tools (Swift 6).

## Install

### With Homebrew

This repository is also a Homebrew tap. Tap it once, then install:

```sh
brew tap vincenzorm117/roz https://github.com/vincenzorm117/roz
brew install roz
```

Homebrew installs the prebuilt binary for your Mac from the latest release and checks its SHA-256. Later releases arrive with `brew upgrade roz`.

### From a release

Each release has a prebuilt binary for Apple silicon (`arm64`) and Intel (`x86_64`), with a SHA-256 checksum:

```sh
# Pick your Mac's architecture: arm64 (Apple silicon) or x86_64 (Intel)
arch=$(uname -m)

# Download the archive and its checksum, and check them
base=https://github.com/vincenzorm117/roz/releases/download/v1.0.0
curl -fLO "$base/roz-1.0.0-macos-${arch}.tar.gz"
curl -fLO "$base/roz-1.0.0-macos-${arch}.tar.gz.sha256"
shasum -a 256 -c "roz-1.0.0-macos-${arch}.tar.gz.sha256"

# Unpack it and put roz on your PATH
tar -xzf "roz-1.0.0-macos-${arch}.tar.gz"
sudo mkdir -p /usr/local/bin
sudo install -m 755 roz /usr/local/bin/roz
```

To install without `sudo`, put it in a folder you own that's on your `PATH`, for example `install -m 755 roz ~/.local/bin/roz`.

If you download the archive in a web browser instead, macOS marks it as downloaded from the internet and may refuse to run `roz`. Clear that mark once after unpacking:

```sh
xattr -d com.apple.quarantine roz
```

### From source

```sh
git clone https://github.com/vincenzorm117/roz.git
cd roz
swift build -c release
sudo mkdir -p /usr/local/bin
sudo install -m 755 .build/release/roz /usr/local/bin/roz
```

A build from source reports its version as `dev`.

### Check it works

```sh
$ roz version
1.0.0
```

### zsh completion

Roz comes with a zsh completion, [`completions/_roz`](completions/_roz). Press Tab to complete commands, flags (type `-` first), file names for `set`, `rm` and `clear`, and the tag names in use in the folder Roz will work in:

```
% roz set notes.txt -- <Tab>
Needs\ review  Personal  Urgent  Work
```

Homebrew installs it for you (from the release after v1.0.0 on); start a new shell to pick it up. Otherwise, put `_roz` in a folder on your `$fpath` before `compinit` runs in your `~/.zshrc`:

```sh
mkdir -p ~/.zsh/completions
cp completions/_roz ~/.zsh/completions/
# in ~/.zshrc, before compinit:
fpath=(~/.zsh/completions $fpath)
```

## Usage

```
roz [-d <dir>] [ls] [-a] [-p] [-r] [-S] [-t | -T] [<tag> ...]
roz [-d <dir>] find [-b | -d] [-a] [-p] [-S] [-t | -T] [<tag> ...]
roz [-d <dir>] search <tag> [<tag> ...]
roz [-d <dir>] tags
roz [-d <dir>] set <file> [<file> ...] -- <tag> [<tag> ...]
roz [-d <dir>] rm <file> [<file> ...] -- <tag> [<tag> ...]
roz [-d <dir>] clear <file> [<file> ...]
roz help | -h | --help
roz version | --version
```

Tags match without regard to case, as in Finder: `work`, `Work` and `WORK` are the same tag. Hidden files and folders are skipped unless you add `-a`.

The examples below all run in this folder:

```
budget.xlsx                  Work, Urgent
notes.txt                    Personal
report.pdf                   Work, Urgent
Projects/                    Work
Projects/roz/spec.md         Work
Projects/roz/old-draft.md    Archive
Projects/site/index.html     Work
```

### `ls`: list entries

`roz ls` lists the entries in the current folder, in Finder's order. `ls` is the default command, so plain `roz` does the same.

```
$ roz
budget.xlsx
notes.txt
Projects
report.pdf
```

Add `-t` (or `--tags`) to show each entry's tags in a second column. `-T` (or `--no-tags`) shows just the names, which is the default. The flag goes before any tags, and if you give both, the last one wins.

```
$ roz -t
budget.xlsx  Work, Urgent
notes.txt    Personal
Projects     Work
report.pdf   Work, Urgent
```

Give one or more tags to list only the entries that have every one of them:

```
$ roz Work
budget.xlsx
Projects
report.pdf

$ roz ls -t work urgent
budget.xlsx  Work, Urgent
report.pdf   Work, Urgent
```

Hidden entries, such as dotfiles, are skipped unless you add `-a` (or `--all`). If the folder also had a hidden `.env` file:

```
$ roz -a
.env
budget.xlsx
notes.txt
Projects
report.pdf
```

Add `-r` (or `--reverse`) to list in reverse order:

```
$ roz -r
report.pdf
Projects
notes.txt
budget.xlsx
```

Add `-S` (or `--size`) to sort by size, largest first. Folders count as size 0, since their contents aren't added up, and entries of the same size stay in Finder's order. With `-r`, the smallest come first. Here `report.pdf` is 5 KB, `budget.xlsx` 1 KB and `notes.txt` a few bytes:

```
$ roz -S
report.pdf
budget.xlsx
notes.txt
Projects
```

Add `-p` (or `--slash`) to put a `/` after folder names, as `ls -p` does. Packages such as `.app` bundles count as folders; symlinks don't.

```
$ roz -p -t
budget.xlsx  Work, Urgent
notes.txt    Personal
Projects/    Work
report.pdf   Work, Urgent
```

To filter by a tag with the same name as a command, such as `set` or `find`, write `ls` out: `roz ls set`.

### `find`: search every folder below

`roz find` searches the current folder and every folder inside it, and prints each match's path.

```
$ roz find Work
budget.xlsx
Projects
report.pdf
Projects/roz/spec.md
Projects/site/index.html
```

As with `ls`, `-t` (or `--tags`) adds each match's tags after its path, and `-T` (or `--no-tags`) shows just the paths, which is the default:

```
$ roz find -t Work
budget.xlsx  Work, Urgent
Projects  Work
report.pdf  Work, Urgent
Projects/roz/spec.md  Work
Projects/site/index.html  Work
```

The search is breadth-first by default (`-b` or `--breadth`): everything one level down, then two levels down, and so on. Use `-d` or `--depth` for depth-first, which lists a folder's contents right after the folder. Both find the same entries. The flags go right after `find`, before any tags, in any order; if you give two of the same kind, the last one wins.

```
$ roz find -d Work
budget.xlsx
Projects
Projects/roz/spec.md
Projects/site/index.html
report.pdf
```

With no tags, `find` lists every entry in the tree:

```
$ roz find
budget.xlsx
notes.txt
Projects
report.pdf
Projects/roz
Projects/site
Projects/roz/old-draft.md
Projects/roz/spec.md
Projects/site/index.html
```

Hidden entries are skipped, and hidden folders aren't searched, unless you add `-a` (or `--all`), as with `ls`. `-p` (or `--slash`) puts a `/` after folder paths, also as with `ls`:

```
$ roz find -p
budget.xlsx
notes.txt
Projects/
report.pdf
Projects/roz/
Projects/site/
Projects/roz/old-draft.md
Projects/roz/spec.md
Projects/site/index.html
```

`-S` (or `--size`) sorts the matches by size, largest first, as with `ls`; matches of the same size stay in the `-b`/`-d` order. Because the matches can only be sorted once all are found, `find -S` prints them all at the end instead of as it goes. With `Projects/roz/spec.md` at 3 KB:

```
$ roz find -S Work
report.pdf
Projects/roz/spec.md
budget.xlsx
Projects
Projects/site/index.html
```

`find` doesn't look inside packages (such as `.app` bundles) or symlinked folders. Without `-S`, matches print as they're found, so `roz find Work | head` stops as soon as it has enough.

### `search`: search the whole computer

`roz search` asks Spotlight for every file and folder on your Mac that has every given tag, wherever it is, and prints their full paths in Finder's order. It's the same search as `mdfind 'kMDItemUserTags == "Work"c'`, done through Spotlight's own API, so it's fast even across your whole disk.

```
$ roz search Work
/Users/you/Documents/budget.xlsx
/Users/you/Documents/Projects
/Users/you/Documents/Projects/roz/spec.md
/Users/you/Documents/Projects/site/index.html
/Users/you/Documents/report.pdf

$ roz search work urgent
/Users/you/Documents/budget.xlsx
/Users/you/Documents/report.pdf
```

With `-d`, Spotlight searches only that folder and the folders inside it, as `mdfind -onlyin` does. The paths are still printed in full:

```
$ roz -d ~/Documents/Projects search work
/Users/you/Documents/Projects/roz/spec.md
/Users/you/Documents/Projects/site/index.html
```

`search` needs at least one tag and takes no flags. Because it relies on Spotlight's index, it only finds what Spotlight has indexed: folders you've excluded in System Settings, and places Spotlight skips such as `/tmp`, aren't searched, and a tag you've just added can take a moment to show up.

### `tags`: list every tag in use

`roz tags` lists each tag used in the current folder, with how many entries have it, most-used first. It doesn't look inside subfolders.

```
$ roz tags
Work      3
Urgent    2
Personal  1
```

### `set`: add tags

`roz set` adds tags to one or more files or folders. List the files, then `--`, then the tags. Tags a file already has are left alone, and its other tags are kept.

```
$ roz set notes.txt -- Ideas
$ roz ls -t Personal
notes.txt  Personal, Ideas

$ roz set report.pdf budget.xlsx -- Q3 "Needs review"
```

A tag that Finder already knows, such as `Red` or `Blue`, gets Finder's color for it.

### `rm`: remove tags

`roz rm` removes tags from one or more files or folders, in the same order as `set`: files, then `--`, then tags. Tags a file doesn't have are ignored.

```
$ roz rm budget.xlsx -- urgent
$ roz ls -t Work
budget.xlsx  Work
Projects     Work
report.pdf   Work, Urgent
```

### `clear`: remove every tag

`roz clear` removes all the tags from one or more files or folders. Everything after `clear` is a file name.

```
$ roz clear notes.txt
$ roz ls -t
budget.xlsx  Work
notes.txt
Projects     Work
report.pdf   Work, Urgent
```

### `-d`: work in another folder

`-d <dir>` (or `--dir <dir>`) runs any command as if you had run `cd <dir>` first. It goes right after `roz`, before the command.

```
$ roz -d Projects find Work
roz/spec.md
site/index.html

$ roz -d ~/Downloads set invoice.pdf -- Receipts
```

### `help` and `version`

```
$ roz help        # or -h, --help: show a short guide to every command
$ roz version     # or --version: show the version number
1.0.0
```

## Notes

- **Symlinks:** tags are read from and written to the file a link points to, not the link itself. A link that points nowhere counts as a missing file.
- **All or nothing for missing files:** `set`, `rm` and `clear` check that every file exists before changing any. If one is missing, Roz reports it and changes nothing.
- **Names that start with `-`:** in `set` and `rm`, write a file like that as `./-notes.txt`. Tags after `--` can start with `-`. After `clear`, every argument is a file, so `roz clear -notes.txt` works.

## Exit status

| Code | Meaning |
|------|---------|
| `0` | Success. |
| `1` | Something couldn't be done, such as a missing file or a folder Roz can't read. The error is printed, and Roz still does what it can. |
| `2` | The command was written wrong. Roz prints what's wrong and how to fix it. |

```
$ roz set missing.txt -- Work
roz: set: missing.txt: No such file or directory

$ roz find Work -b
roz: find: -b must come before the tags (try 'roz find -b <tag>')
```

## Development

```sh
swift build        # build a debug binary at .build/debug/roz
swift test         # run the tests
```

With [just](https://github.com/casey/just) installed (`brew install just`), the [justfile](justfile) wraps these and more. Run `just` to list the recipes, for example `just test`, `just run ls Work`, `just smoke` and `just install`.

### Releasing

Every merge to `main` starts a release. The [Release workflow](.github/workflows/release.yml) waits for approval before it does anything: open the run in the Actions tab, choose **Review deployments**, and approve the `release` environment. It then picks the version, builds and tests both architectures, publishes a GitHub release with the binaries and checksums, and points the Homebrew formula at it.

The version is the latest release tag, bumped by a keyword in any of the merged commit messages, including the PR title:

| Keyword | Bump | Example |
|---------|------|---------|
| `[major]` | major | `v1.2.1` → `v2.0.0` |
| `[minor]` | minor | `v1.2.1` → `v1.3.0` |
| none | patch | `v1.2.1` → `v1.2.2` |
| `[skip release]` | no release, and no approval asked for | |

The biggest bump wins, and the run's name shows which one was picked (such as "Release (minor) for …") so you can check it before approving. To skip a release after merging, reject the approval instead.
