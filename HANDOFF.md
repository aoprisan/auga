# auga: where we are, 2026-12-26

## State

- Everything is on `main` and pushed. The last code change is `17a5f92`; `just check` passes, 40 tests.
- Done and pushed: find references, rename of locals and parameters, types through calls, loops and patterns, types of closure parameters.
- The installed `~/.local/bin/auga` is older: it has references and rename, but not the two type changes.
- The local branch `closure-types` is merged and can be deleted.

## First: try it in Zed

Only completion and call help have been tried in Zed, in their old form. Everything else was tested outside it.

1. `just install`, then in Zed `editor: restart language server`.
2. Find references on a local, a function and a struct.
3. F2 on a local. Then on something it should refuse, such as a function.
4. Completion after `for l in lines { l.`, `.Some(l) => l.`, `lines.first()?.` and `lines.find_index { l => l.`, with a type from the project.

## Next

In the order proposed. If files often change outside the editor (`git pull`, branch switches), take 3 first.

1. **Types known only through a trait.** With `I: std.Iter<T>`, `T` is unknown, because `read_sig` and `read_source` skip `impl` lines. This looks like the main gap in `kvisl` (types for 418 of 927 `let`s) and may help `leikari` (738 of 1,033).
   - Example line in `std.sig`: `impl std.Iter<std.text.Char> for std.text.Chars`.
   - Starting points: `fits` and `signature_of` in `types.blood`, `bindings` and `element_of` in `infer.blood`. `signature_of` drops the bounds today.
   - `for` over any type with an `Iter` impl should then work too.
2. **A missed reference in `hlaut`.** `Error.Api { .. }.is_temporary()` (`hlaut/client_tests.blood:37`) isn't found. The cause is unknown. Not listed in `CLAUDE.md` yet.
3. **Reindex on `workspace/didChangeWatchedFiles`.** Files that aren't open keep their old contents until a restart.
4. **Bump the grammar `rev`** when `anomalyco/tree-sitter-blood` updates. Not checked whether it has.

Smaller known gaps: what `.Err(e)` holds after `try`; `.Some`-style variants without their enum's name in references.

## Checking a change to types or scopes

`CLAUDE.md` has the rules: the compiler judges, on copies of the sibling repositories. Last results, to compare with:

| Check | Result |
|---|---|
| Types written into `let`s | 5,012 written, all accepted |
| Closure parameters | 361 of 495 known, all accepted |
| Names from `for` | 1,385 of 1,572 known |
| Names from `is` | 678 of 871 known |
| Names from `match` | 1,035 of 1,339 known |
| Every local renamed | 8 of 9 repositories pass; `dreyri` fails only in its derive generators, as before |
| Callers compared with `blood show --callers` | `auga` 757 and `sponn` 74, none missed |
| Completion after an edit, `skeyti/session.blood` | median 4 ms, at most 7 ms |

Not every known name from a pattern could be probed: 2,506 of 3,098 were, and all of those were accepted.

The scripts are in a temporary folder that a reboot can clear: `/private/tmp/claude-502/s/246489857627/scratchpad`.

- `drv/ann2.sh`: inferred types into `let`s; with `KEEP=pat.keep`, into patterns and closures. `R="kvisl"` limits it to some repositories.
- `drv/unplace.py COPY`: run after `KEEP=pat.keep`, for each copy in `ann/out`. Takes out probes that landed where the name isn't in scope, then checks again.
- `drv/oracle.sh`: unique names for all locals.
- `drv/cmp.py REPO`: callers. Uses the binary `refs/refs`, which must be rebuilt from the current sources first.
- `drv/speed.py SERVER..`: completion times.

## Rules

- Look signatures up with `blood map --sig`; don't guess.
- `just check` before every commit.
- Ask before pushing, each time.
- Don't add what `blood lsp` already has.
