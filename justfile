default: check

# Everything that must pass before a commit
check:
    blood check --all-errors
    blood test
    blood lint
    cd editors/zed && cargo check
    cd editors/auga-lsp && cargo check

build:
    blood build program.main -o auga

# Puts `auga` where the Zed extension looks for it
install: build
    mkdir -p ~/.local/bin
    install -m 755 auga ~/.local/bin/auga

# Builds the macOS file of a tagged version and adds it to that draft release. Run it on a Mac.
release-macos tag:
    #!/bin/sh
    set -eu
    test "$(uname -sm)" = "Darwin arm64"
    test "$(gh release view {{tag}} --json isDraft --jq .isDraft)" = true
    root=$PWD
    dir=$(mktemp -d)
    trap 'git -C "$root" worktree remove --force "$dir/src"; rm -rf "$dir"' EXIT
    git worktree add "$dir/src" {{tag}}
    cd "$dir/src"
    blood check --all-errors
    blood test
    blood build program.main -o auga
    COPYFILE_DISABLE=1 tar --no-xattrs -czf ../auga-macos-arm64.tar.gz auga LICENSE
    cd ..
    gh release download {{tag}} -R aoprisan/auga -p SHA256SUMS.txt
    grep -v macos SHA256SUMS.txt > sums
    shasum -a 256 auga-macos-arm64.tar.gz >> sums
    mv sums SHA256SUMS.txt
    gh release upload {{tag}} -R aoprisan/auga --clobber auga-macos-arm64.tar.gz SHA256SUMS.txt
