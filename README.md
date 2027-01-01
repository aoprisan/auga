# auga

Completion, call help, find references and rename for [Blood](https://blood-lang.org), written in Blood, plus a Zed extension that runs it beside the compiler's own `blood lsp`. (*Auga* is Old Norse for "eye".)

| Server | Gives you |
|---|---|
| `blood lsp` (official) | Errors, hover, go to definition, symbols, folding |
| `auga` (this repo) | Completion, call help, find references, rename |

## Install

Needs Blood 0.0.30 and Rust through rustup, which Zed uses to build the extension.

1. `just install` builds `auga` into `~/.local/bin`.
2. In Zed, run `zed: install dev extension` and pick `editors/zed`. Remove any other Blood extension first: they share the id `blood`.

If Zed can't find a server, set `lsp.blood.binary.path` or `lsp.auga.binary.path` in its settings.

`editors/auga-lsp` is a second extension with `auga` alone, for use beside another extension that provides the Blood language. It downloads the latest release when `auga` isn't on PATH. Install one of the two, not both. It isn't published yet.

## Use it as a library

A Blood editor can call `auga` without LSP, as [stafr](https://github.com/aoprisan/stafr) does. `load` reads a project, `Project.show` adds unsaved text, and `complete`, `help`, `references`, `rename_in` and `about` answer from it. Positions are bytes.

`load` reports files it can't read on stderr. A program that draws on the terminal should provide `std.sys.Stdio.Null` around it.

## Release

1. Set the version in both `package.blood` files, `server.blood`, both `extension.toml` files and both `Cargo.toml` files.
2. Push a tag such as `v0.1.0`. `.github/workflows/release.yml` builds Linux x86-64 and arm64, and makes a draft release.
3. On a Mac with Apple Silicon, `just release-macos v0.1.0` adds the macOS file.
4. Look at the draft and publish it. The extension finds published releases only.

Or make the release on GitHub's page, with a new tag, in place of steps 2 to 4. Mark it as a pre-release until the workflow has added the Linux files, so that the extension doesn't find it without them. `just release-macos` works on drafts only.

## How it works

`auga` reads `std.sig` and `pkg.sig` from the toolchain your project pins, then your own `.blood` files. Packages are listed only when a manifest names them. It makes no network calls and writes no files.

## Limits

- Types follow what is written: annotations, calls, fields, indexing, `?` and `??`, `for` loops, the patterns in `let`, `match` and `is`, closures given to a call, `scope`, `fork`, `provide` and `try` blocks, and what `impl` lines say of a trait, such as `T` in `I: std.Iter<T>`. Where that isn't enough, nothing is offered. Among what gets nothing: a `match` used as a value, `all` and `race`, the names in a `catch`, and a `.Err` when there is more than one kind of error.
- Find references is exact for locals. A method or field is found only where the type before the dot is known by the rule above. `.Some`-style variants without their enum's name are found in patterns only.
- Rename works on locals, and on the functions, types, constants, fields and variants of your project, in all of its files. It leaves comments and text in quotes alone. It doesn't rename what a service, trait or layer has inside, nor a type that derives something other than `Eq`, `Show`, `Copy`, `Ord`, `Hash` or `Default`, such as `std.Json`, whose output has the names in it. It refuses with a reason when the new name is taken, when something outside the function may read a parameter's name (an attribute, or a derive on a service), or when it can't tell what one of the uses means.
- Files that change outside the editor are read again when the editor says so, as Zed does. One that can't watch files needs a restart of the server after changing branches.
- Blood is pre-alpha. A new release can change the `.sig` format or the syntax `symbols.blood` reads.

## Layout

| File | Job |
|---|---|
| `scan.blood` | Tokens; is the cursor in code, text or a comment, and inside which brackets |
| `symbols.blood` | Reads declarations from `.sig` files and source |
| `complete.blood` | Completion and call help; no I/O |
| `scopes.blood` | Which declaration each local belongs to; no I/O |
| `references.blood` | Find references; no I/O |
| `rename.blood` | Rename of a local, and when to refuse; no I/O |
| `spread.blood` | Rename of what a project declares, in all of its files; no I/O |
| `types.blood` | Types as text, read from declarations: fields, variants, signatures, generics, traits |
| `infer.blood` | The type of an expression or local |
| `project.blood` | Finds the toolchain and the project's files |
| `server.blood` | LSP messages; no I/O |
| `serve.blood` | stdin and stdout |
| `about.blood` | What a name means and where it is declared, for the library only |
| `program` | The `auga` program, which only starts `serve.blood` |
| `editors/auga-lsp` | A Zed extension with `auga` alone, which can download it |
| `editors/zed` | The Zed extension: Blood's official queries, tasks, and a small Rust launcher |

`languages/blood` is based on Anomaly's MIT-licensed Zed files.
