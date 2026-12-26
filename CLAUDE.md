# auga

Language server in Blood that adds what `blood lsp` lacks. Read `README.md` for the layout and `AGENTS.md` for Blood basics.

- Run `just check` before finishing. Look signatures up with `blood map --sig`; don't guess them.
- Only `main.blood` and `project.blood` may do I/O.
- Never write to stdout except through the framing in `serve`: it corrupts the protocol.
- When unsure of a type, offer nothing. A wrong completion is worse than none.
- Don't add a feature `blood lsp` already has. When it gains completion, delete ours.

## Next

1. Find references, then rename of locals.
2. Types from `match` arms, `for` loops and call chains.
3. Reindex on `workspace/didChangeWatchedFiles`.
4. Bump the grammar `rev` when `anomalyco/tree-sitter-blood` updates.
