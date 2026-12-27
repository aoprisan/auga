default: check

# Everything that must pass before a commit
check:
    blood check --all-errors
    blood test
    blood lint
    cd editors/zed && cargo check
    cd editors/auga-lsp && cargo check

build:
    blood build -o auga

# Puts `auga` where the Zed extension looks for it
install: build
    mkdir -p ~/.local/bin
    install -m 755 auga ~/.local/bin/auga
