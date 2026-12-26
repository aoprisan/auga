# auga

Completion and call help for [Blood](https://blood-lang.org), written in Blood, plus a Zed extension that runs it beside the compiler's own `blood lsp`. (*Auga* is Old Norse for "eye".)

| Server | Gives you |
|---|---|
| `blood lsp` (official) | Errors, hover, go to definition, symbols, folding |
| `auga` (this repo) | Completion and call help |

## Install

Needs Blood 0.0.23 and Rust through rustup, which Zed uses to build the extension.

1. `just install` builds `auga` into `~/.local/bin`.
2. In Zed, run `zed: install dev extension` and pick `editors/zed`. Remove any other Blood extension first: they share the id `blood`.

If Zed can't find a server, set `lsp.blood.binary.path` or `lsp.auga.binary.path` in its settings.

## How it works

`auga` reads `std.sig` and `pkg.sig` from the toolchain your project pins, then your own `.blood` files. Packages are listed only when a manifest names them. It makes no network calls and writes no files.

## Limits

- Types come from what the source says: `x: T`, `let x = T.new()`, `let x = T { .. }`. There is no inference, so call chains (`f().`) and closure parameters get nothing.
- Unopened files are read once, at startup. Restart the server after changing branches.
- Blood is pre-alpha. A new release can change the `.sig` format or the syntax `symbols.blood` reads.

## Layout

| File | Job |
|---|---|
| `scan.blood` | Is the cursor in code, text or a comment, and inside which brackets |
| `symbols.blood` | Reads declarations from `.sig` files and source |
| `complete.blood` | Completion and call help; no I/O |
| `project.blood` | Finds the toolchain and the project's files |
| `server.blood` | LSP messages; no I/O |
| `main.blood` | stdin and stdout |
| `editors/zed` | The Zed extension: Blood's official queries, tasks, and a small Rust launcher |

`languages/blood` is based on Anomaly's MIT-licensed Zed files.
