# auga: where we are, 2026-12-26

## State

- The four items of the last handoff are done, on `claude/busy-franklin-u0c17t`, not yet merged. All of `just check` passes, 50 tests.
- Not tried in Zed. The installed `~/.local/bin/auga` is older than all of this.

What changed:

1. **Types known only through a trait.** `impl` lines are read, from `.sig` files (only traits with type arguments) and from source. `T` in `I: std.Iter<T>` follows from them, `for` walks anything with a `std.Iter`, and a trait's functions are found after a dot. Two answers count as none.
2. **Inside generic code** `T`, `I` and `Self` are now types, with the traits their bounds give. This was most of the gap in `kvisl`.
3. **Labels in a row are one argument**, so `verify.property(seed: 1, trials: 2) { mut t => .. }` gives `t` its type.
4. **The missed reference in `hlaut`.** Variants that stand on lines of their own, without commas, weren't seen as variants.
5. **Files that change on disk** are read again: the server asks the editor to watch `**/*.blood`. Open files keep what the editor shows. Closing a file also reads the project again.
6. **`.Err(e)` after `try`** has a type when the call has one kind of error.
7. **`.Some`-style variants** are found by references when they stand in a pattern.
8. The grammar `rev` is still the newest one.

## First: try it in Zed

1. `just install`, then in Zed `editor: restart language server`.
2. Find references on a local, a function, a struct, and a variant that a `match` uses.
3. F2 on a local. Then on something it should refuse, such as a function.
4. Completion after `for l in lines { l.`, `.Some(l) => l.`, `lines.first()?.` and `lines.find_index { l => l.`, with a type from the project.
5. In `kvisl`, inside an `impl std.Iter<T> for ..`: `s.source.`, and `item.` after `s.source.next()`.
6. Switch branches in a terminal, then complete something that only the new branch has.

## Next

See `CLAUDE.md`. The type arguments of a struct literal are the last known miss of references in `kvisl` (`channel_tests.blood:303`).

## Checking a change to types or scopes

`CLAUDE.md` has the rules: the compiler judges, on copies of the sibling repositories. The scripts were written anew this time and are gone again; they weren't kept in the repository. Last results, on `hlaut`, `kvisl`, `leikari`, `skeyti`, `sponn`, `dreyri`, `stafr` and `hird`:

| Check | Result |
|---|---|
| Types written into `let`s | 6,085 written. 3 refused, in `hird`: the type is right, but the value is a `view` of it |
| `let`s with a whole type in `kvisl` | 827 of 968, was 453 |
| `let`s with a whole type in `leikari` | 965 of 1,305, was 917. What is left is nearly all `fork` and `scope` |
| Closure parameters | 489 of 490 known |
| Names from `for` | 1,901 of 2,019 known |
| Names from `is` | 1,051 of 1,081 known |
| Names from `match` and `catch` | 1,368 of 1,541 known |
| Names from patterns and closures, probed | 4,738 tried, 109 taken out because the probe didn't fit there; none had the wrong type |
| What `scopes.blood` says of each name | The same as before, token by token |
| Callers compared with `blood show --callers` | `auga` 950, `sponn` 143 and `hlaut` 284, none missed; `kvisl` 1,578, 1 missed, was 57; `skeyti` 3,632, 39 missed, was 44, not looked into; `dreyri`, `stafr` and `hird` not compared |
| Half-typed files, sent to the server | 11,200 requests, no crash |
| Completion after an edit, `skeyti/session.blood` | median 6 ms, at most 7 ms; 0.7 ms more than before |

- `blood show --callers` goes by name inside `x.with { r => r.stop() }`: it lists 11 callers in `leikari` that aren't.
- A type that is `priv` in another file can't be written by its full name. Take `priv` off the types in the copy first.

## Rules

- Look signatures up with `blood map --sig`; don't guess.
- `just check` before every commit.
- Ask before pushing, each time.
- Don't add what `blood lsp` already has.
