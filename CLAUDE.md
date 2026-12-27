# auga

Language server in Blood that adds what `blood lsp` lacks. Read `README.md` for the layout and `AGENTS.md` for Blood basics.

- Run `just check` before finishing. Look signatures up with `blood map --sig`; don't guess them.
- Only `serve.blood` and `project.blood` may do I/O. `program/` holds only `main`: Blood refuses a fetched package that provides `std.sys.Host`, and `stafr` fetches this one as a library.
- Never write to stdout except through the framing in `serve`: it corrupts the protocol.
- When unsure of a type, offer nothing. A wrong completion is worse than none, and rename refuses when in doubt.
- Don't add a feature to the server that `blood lsp` already has. When it gains completion, delete ours. `about.blood` is for `stafr`, which doesn't run `blood lsp`: the server doesn't offer it.
- `stafr` pins a commit of this repository. Keep what it calls stable: `load`, `Project.show`, `complete`, `help`, `references`, `can_rename_in`, `rename_in` and `about`.
- After changing `scopes.blood`, let the compiler judge it: in a copy of the sibling repositories, give every local a unique name by its role, then run `blood check` and `blood test` there. For `rename.blood`, rename each local to another name from the same item and apply what it accepts. For `spread.blood`, give each declaration a new name, one after the other in the same copy.

- After changing `infer.blood` or `types.blood`, let the compiler judge them too: in a copy, write each inferred type into its `let`, put `let _c: view TYPE = name` where a pattern's name comes into scope, then run `blood check`. No inferred type may be refused. (Three in `hird` are, since the value is a `view` of that type.)
- `blood show --callers` matches by name inside a closure given to a call (`v.drain_with { move x => x.close() }`), so what it lists beyond ours may be wrong: check before calling it a gap.

## Next

1. Bump the grammar `rev` when `anomalyco/tree-sitter-blood` updates.
2. The type arguments of a struct literal, from its fields: `DedupSource { op, source }` is `DedupSource<_, _>` today.
3. The names in a `catch`, and what `match`, `all` and `race` give.
