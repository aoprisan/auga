# auga

Language server in Blood that adds what `blood lsp` lacks. Read `README.md` for the layout and `AGENTS.md` for Blood basics.

- Run `just check` before finishing. Look signatures up with `blood map --sig`; don't guess them.
- Only `main.blood` and `project.blood` may do I/O.
- Never write to stdout except through the framing in `serve`: it corrupts the protocol.
- When unsure of a type, offer nothing. A wrong completion is worse than none, and rename refuses when in doubt.
- Don't add a feature `blood lsp` already has. When it gains completion, delete ours.
- After changing `scopes.blood`, let the compiler judge it: in a copy of the sibling repositories, give every local a unique name by its role, then run `blood check` and `blood test` there. For `rename.blood`, rename each local to another name from the same item and apply what it accepts.

- After changing `infer.blood` or `types.blood`, let the compiler judge them too: in a copy, write each inferred type into its `let`, put `let _c: view TYPE = name` where a pattern's name comes into scope, then run `blood check`. No inferred type may be refused.

## Next

1. Bump the grammar `rev` when `anomalyco/tree-sitter-blood` updates.
2. The type arguments of a struct literal, from its fields: `DedupSource { op, source }` is `DedupSource<_, _>` today.
3. What `fork`, `scope` and `provide` blocks give, and the names in a `catch`.
