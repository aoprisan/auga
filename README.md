# auga

Completion, call help, find references and rename for [Blood](https://blood-lang.org), written in Blood, plus a Zed extension that runs it beside the compiler's own `blood lsp`. (*Auga* is Old Norse for "eye".)

| Server | Gives you |
|---|---|
| `blood lsp` (official) | Errors, hover, go to definition, symbols, folding |
| `auga` (this repo) | Completion, call help, find references, rename of locals |

## Install

Needs Blood 0.0.23 and Rust through rustup, which Zed uses to build the extension.

1. `just install` builds `auga` into `~/.local/bin`.
2. In Zed, run `zed: install dev extension` and pick `editors/zed`. Remove any other Blood extension first: they share the id `blood`.

If Zed can't find a server, set `lsp.blood.binary.path` or `lsp.auga.binary.path` in its settings.

## How it works

`auga` reads `std.sig` and `pkg.sig` from the toolchain your project pins, then your own `.blood` files. Packages are listed only when a manifest names them. It makes no network calls and writes no files.

## Limits

- Types follow what is written: annotations, calls, fields, indexing, `?` and `??`, `for` loops, and the patterns in `let`, `match` and `is`. Where that isn't enough, nothing is offered. Parameters of a closure get nothing unless their type is written, nor does what a `.Err` holds after `try`.
- Find references is exact for locals. A method or field is found only where the type before the dot is known by the rule above, so uses on a closure's parameter are missing. `.Some`-style variants without their enum's name are left out too.
- Rename works on locals and parameters only. It refuses with a reason when the new name is taken, when something outside the function may read a parameter's name (an attribute, or a derive on a service), or when the code can't be followed.
- Unopened files are read once, at startup. Restart the server after changing branches.
- Blood is pre-alpha. A new release can change the `.sig` format or the syntax `symbols.blood` reads.

## Layout

| File | Job |
|---|---|
| `scan.blood` | Tokens; is the cursor in code, text or a comment, and inside which brackets |
| `symbols.blood` | Reads declarations from `.sig` files and source |
| `complete.blood` | Completion and call help; no I/O |
| `scopes.blood` | Which declaration each local belongs to; no I/O |
| `references.blood` | Find references; no I/O |
| `rename.blood` | Rename of locals, and when to refuse; no I/O |
| `types.blood` | Types as text, read from declarations: fields, variants, signatures, generics |
| `infer.blood` | The type of an expression or local |
| `project.blood` | Finds the toolchain and the project's files |
| `server.blood` | LSP messages; no I/O |
| `main.blood` | stdin and stdout |
| `editors/zed` | The Zed extension: Blood's official queries, tasks, and a small Rust launcher |

`languages/blood` is based on Anomaly's MIT-licensed Zed files.
