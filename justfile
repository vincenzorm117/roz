# Tasks for working on roz. Run `just` to list them.

# Where `just install` puts the binary and the zsh completion
prefix := env("PREFIX", "/usr/local")
bindir := prefix / "bin"
completions_dir := env("ROZ_COMPLETIONS_DIR", home_directory() / ".zsh/completions")

# List the recipes
default:
    @just --list --unsorted

# Build a debug binary and print where it is
build:
    swift build
    @echo "Built $(swift build --show-bin-path)/roz"

# Build an optimized binary and print where it is
release:
    swift build -c release
    @echo "Built $(swift build -c release --show-bin-path)/roz"

# Run the tests, optionally only those matching a filter (e.g. `just test ListCommand`)
test filter="":
    swift test {{ if filter != "" { "--filter " + filter } else { "" } }}

# Run the debug build with the given arguments (e.g. `just run ls Work`)
run *args:
    swift run roz {{ args }}

# Build both architectures in release mode and check each binary is what was asked for
universal:
    #!/usr/bin/env bash
    set -euo pipefail
    # [Step] Build each architecture and check lipo reports exactly that one
    for arch in arm64 x86_64; do
        swift build -c release --arch "$arch"
        bin="$(swift build -c release --arch "$arch" --show-bin-path)/roz"
        archs="$(lipo -archs "$bin")"
        # [Case] If the binary holds any other architecture, fail
        if [ "$archs" != "$arch" ]; then
            echo "expected exactly $arch, got: $archs" >&2
            exit 1
        fi
        echo "$arch: $bin"
    done

# Run the same smoke test CI runs against the release build
smoke: release
    #!/usr/bin/env bash
    set -euo pipefail
    bin="$(swift build -c release --show-bin-path)/roz"
    # [Step] Make a directory with one file; `roz -d <dir>` should list just that file
    dir="$(mktemp -d)"
    trap 'rm -rf "$dir"' EXIT
    touch "$dir/hello"
    output="$("$bin" -d "$dir")"
    # [Case] If the listing isn't just the one file, fail
    if [ "$output" != "hello" ]; then
        echo "expected output 'hello', got: $output" >&2
        exit 1
    fi
    # [Step] Check `roz version` and `roz --version` both print the local version, `dev`
    for flag in version --version; do
        output="$("$bin" "$flag")"
        # [Case] If the flag prints anything else, fail
        if [ "$output" != "dev" ]; then
            echo "roz $flag: expected 'dev', got: $output" >&2
            exit 1
        fi
    done
    echo "smoke test passed"

# Install the release build to $PREFIX/bin (default /usr/local) and the zsh completion to ~/.zsh/completions
install: release
    mkdir -p "{{ bindir }}" "{{ completions_dir }}"
    install -m 755 "$(swift build -c release --show-bin-path)/roz" "{{ bindir }}/roz"
    install -m 644 completions/_roz "{{ completions_dir }}/_roz"
    @echo "Installed {{ bindir }}/roz and {{ completions_dir }}/_roz"

# Remove what `just install` put in place
uninstall:
    rm -f "{{ bindir }}/roz" "{{ completions_dir }}/_roz"

# Check the shell scripts with shellcheck, and the completion with zsh's parser
lint:
    #!/usr/bin/env bash
    set -euo pipefail
    # [Case] Run shellcheck if it's installed; otherwise say how to get it
    if command -v shellcheck >/dev/null; then
        shellcheck .github/scripts/*.sh
    else
        echo "shellcheck not found, skipping (brew install shellcheck)" >&2
    fi
    # [Step] Check the completion parses as zsh
    zsh -n completions/_roz

# Show the version the next release would get (bump: patch, minor or major)
next-version bump="patch":
    #!/usr/bin/env bash
    set -euo pipefail
    # [Step] Fetch tags so the latest release is known, then find the newest vX.Y.Z tag
    git fetch --tags --quiet
    latest="$(git tag --list 'v[0-9]*.[0-9]*.[0-9]*' --sort=-v:refname | head -n 1)"
    # [Step] Bump it the same way the Release workflow does
    .github/scripts/next-version.sh "$latest" "{{ bump }}"

# Build, test and smoke test, as a check before opening a PR
check: build test smoke

# Delete build products
clean:
    swift package clean
    rm -rf dist
