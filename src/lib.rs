//! VaelJS language support for Zed.
//!
//! This crate is the Rust/Wasm adapter required by the Zed extension
//! registry (`zed-industries/extensions`). Zed loads it as a Wasm
//! component and calls [`VaelJsExtension`] to resolve the language
//! server command for the `vaeljs-lsp` server declared in
//! `extension.toml`.
//!
//! The adapter deliberately does nothing beyond locating the `vjs`
//! (or `vjs-lite`) binary on the user's `PATH` and starting it with
//! the `lsp` subcommand: all language intelligence lives in the
//! `vjs lsp` server shipped with the VaelJS toolchain itself.

use zed_extension_api::{self as zed, Command, Extension, LanguageServerId, Result, Worktree};

/// Binary names tried, in order, when resolving the language server.
const CANDIDATE_BINARIES: [&str; 2] = ["vjs", "vjs-lite"];

/// Builds the [`Command`] for the first available binary.
///
/// `available` is the resolved path for each entry of
/// [`CANDIDATE_BINARIES`], in the same order (`None` when the binary
/// is not on `PATH`). Keeping this helper free of [`Worktree`] makes
/// the selection logic unit-testable without a running Zed.
fn select_command(available: [Option<String>; 2]) -> Result<Command> {
    for binary in available.into_iter().flatten() {
        return Ok(Command {
            command: binary,
            args: vec!["lsp".to_string()],
            env: Vec::new(),
        });
    }
    Err(format!(
        "neither `{}` nor `{}` was found on PATH; install VaelJS \
         (see https://vaeljs.com) so that `{}` is available, then \
         restart Zed",
        CANDIDATE_BINARIES[0], CANDIDATE_BINARIES[1], CANDIDATE_BINARIES[0]
    ))
}

/// The VaelJS Zed extension.
struct VaelJsExtension;

impl Extension for VaelJsExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let available = [
            worktree.which(CANDIDATE_BINARIES[0]),
            worktree.which(CANDIDATE_BINARIES[1]),
        ];
        select_command(available)
    }
}

zed::register_extension!(VaelJsExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_vjs_over_vjs_lite() {
        let command = select_command([
            Some("/usr/local/bin/vjs".to_string()),
            Some("/usr/local/bin/vjs-lite".to_string()),
        ])
        .expect("vjs should be selected");
        assert_eq!(command.command, "/usr/local/bin/vjs");
        assert_eq!(command.args, vec!["lsp".to_string()]);
        assert!(command.env.is_empty());
    }

    #[test]
    fn falls_back_to_vjs_lite() {
        let command = select_command([None, Some("/opt/bin/vjs-lite".to_string())])
            .expect("vjs-lite should be selected");
        assert_eq!(command.command, "/opt/bin/vjs-lite");
        assert_eq!(command.args, vec!["lsp".to_string()]);
    }

    #[test]
    fn errors_when_neither_binary_is_on_path() {
        let error = select_command([None, None]).expect_err("missing binaries must error");
        assert!(error.contains("vjs"), "error should name vjs: {error}");
        assert!(error.contains("vjs-lite"), "error should name vjs-lite: {error}");
        assert!(error.contains("PATH"), "error should mention PATH: {error}");
    }
}
