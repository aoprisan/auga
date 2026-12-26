//! Tells Zed how to start two servers: `blood lsp` and `auga`. It never downloads anything.

use zed_extension_api::{self as zed, settings::LspSettings, Command, LanguageServerId, Result, Worktree};

struct Blood;

impl zed::Extension for Blood {
    fn new() -> Self {
        Blood
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<Command> {
        let id = id.as_ref();
        let env = worktree.shell_env();
        let home = env.iter().find(|(k, _)| k == "HOME").map(|(_, v)| v.clone()).unwrap_or_default();
        let binary = LspSettings::for_worktree(id, worktree).ok().and_then(|s| s.binary);

        let args = match binary.as_ref().and_then(|b| b.arguments.clone()) {
            Some(args) => args,
            None if id == "blood" => vec!["lsp".into()],
            None => vec![],
        };
        let command = binary
            .and_then(|b| b.path)
            .map(|p| match p.strip_prefix("~/") {
                Some(rest) => format!("{home}/{rest}"),
                None => p,
            })
            .or_else(|| worktree.which(id))
            .or_else(|| worktree.which(&format!("{home}/.blood/bin/{id}")))
            .or_else(|| worktree.which(&format!("{home}/.local/bin/{id}")))
            .ok_or_else(|| format!("`{id}` isn't on PATH, in ~/.blood/bin or in ~/.local/bin. Set lsp.{id}.binary.path in Zed's settings."))?;

        Ok(Command { command, args, env })
    }
}

zed::register_extension!(Blood);
