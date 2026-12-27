//! Tells Zed how to start `auga`: the one in the settings, the one on PATH, or the latest release.

use std::fs;
use zed_extension_api::{
    self as zed, settings::LspSettings, Architecture, Command, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus as Status, Os, Result, Worktree,
};

const REPO: &str = "aoprisan/auga";

struct Auga {
    /// The downloaded program, once this run has found it.
    program: Option<String>,
}

/// The release file for a platform. `.github/workflows/release.yml` makes these.
fn asset(os: Os, arch: Architecture) -> Result<&'static str> {
    match (os, arch) {
        (Os::Mac, Architecture::Aarch64) => Ok("auga-macos-arm64.tar.gz"),
        (Os::Linux, Architecture::X8664) => Ok("auga-linux-x86_64.tar.gz"),
        (Os::Linux, Architecture::Aarch64) => Ok("auga-linux-arm64.tar.gz"),
        _ => Err("there is no `auga` release for this platform. Build it, then put it on PATH or set lsp.auga.binary.path in Zed's settings.".into()),
    }
}

fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file())
}

/// The folders of downloaded versions.
fn versions() -> Vec<String> {
    let entries = fs::read_dir(".").into_iter().flatten().flatten();
    entries.filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.starts_with("auga-")).collect()
}

fn download(id: &LanguageServerId) -> Result<String> {
    let (os, arch) = zed::current_platform();
    let name = asset(os, arch)?;
    zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);
    let release = zed::latest_github_release(REPO, GithubReleaseOptions { require_assets: true, pre_release: false })?;
    let folder = format!("auga-{}", release.version);
    let program = format!("{folder}/auga");
    if !is_file(&program) {
        let file = release.assets.iter().find(|a| a.name == name).ok_or_else(|| format!("release {} has no {name}", release.version))?;
        zed::set_language_server_installation_status(id, &Status::Downloading);
        zed::download_file(&file.download_url, &folder, DownloadedFileType::GzipTar)?;
        zed::make_file_executable(&program)?;
        for old in versions().iter().filter(|v| **v != folder) {
            fs::remove_dir_all(old).ok();
        }
    }
    Ok(program)
}

impl Auga {
    fn downloaded(&mut self, id: &LanguageServerId) -> Result<String> {
        if let Some(program) = self.program.as_ref().filter(|p| is_file(p)) {
            return Ok(program.clone());
        }
        // Without a network, a version from before will do.
        let found = download(id).or_else(|why| versions().iter().map(|v| format!("{v}/auga")).find(|p| is_file(p)).ok_or(why));
        zed::set_language_server_installation_status(
            id,
            &match &found {
                Ok(_) => Status::None,
                Err(why) => Status::Failed(why.clone()),
            },
        );
        self.program = found.as_ref().ok().cloned();
        found
    }
}

impl zed::Extension for Auga {
    fn new() -> Self {
        Auga { program: None }
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree).ok().and_then(|s| s.binary);
        let args = binary.as_ref().and_then(|b| b.arguments.clone()).unwrap_or_default();
        let command = match binary.and_then(|b| b.path).or_else(|| worktree.which("auga")) {
            Some(path) => path,
            None => self.downloaded(id)?,
        };
        Ok(Command { command, args, env: worktree.shell_env() })
    }
}

zed::register_extension!(Auga);
