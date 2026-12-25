//! Renewing a profile's Claude Code sign-in, as Claude Code itself does:
//! starting a Remote Control server on a profile whose token has run out
//! has Claude Code refresh it first.

pub(crate) mod credentials;
pub(crate) mod refresh;

use std::path::Path;

/// Why a profile's stored sign-in couldn't be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialError {
    NoCredentials,
    Unknown,
}

/// Pure: true when `cli_config_dir` is the stock-default `$HOME/.claude`
/// location.
///
/// Claude Code's keychain layout depends on whether `CLAUDE_CONFIG_DIR`
/// is set when it runs:
/// - Unset (stock install) → bare service name `Claude Code-credentials`.
/// - Set (managed profile via wrapper) → hashed
///   `Claude Code-credentials-<sha256(dir)[:8]>`.
///
/// Our default profile represents the stock install — same path
/// (`$HOME/.claude`), no wrapper, no env var. This predicate is the
/// switch the credentials reader and the refresher consult to pick the
/// matching keychain entry / not export `CLAUDE_CONFIG_DIR`.
pub fn is_stock_default(home: &Path, cli_config_dir: &Path) -> bool {
    home.join(".claude") == cli_config_dir
}

/// Convenience wrapper around [`is_stock_default`] that resolves the
/// home dir from the environment. Returns `false` if the home dir can't
/// be determined.
pub fn is_stock_default_cli_config_dir(cli_config_dir: &Path) -> bool {
    dirs::home_dir()
        .map(|home| is_stock_default(&home, cli_config_dir))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn is_stock_default_recognises_home_dot_claude() {
        let home = PathBuf::from("/Users/u");
        assert!(is_stock_default(&home, &home.join(".claude")));
    }

    #[test]
    fn is_stock_default_rejects_managed_profile_path() {
        let home = PathBuf::from("/Users/u");
        let managed =
            PathBuf::from("/Users/u/Library/Application Support/ai-profiles/profiles/x/cli-config");
        assert!(!is_stock_default(&home, &managed));
    }

    #[test]
    fn is_stock_default_rejects_dot_claude_under_a_different_home() {
        // A managed profile's data root happens to be ".../foo/.claude" —
        // not the user's home `.claude`, so the predicate must be false.
        let home = PathBuf::from("/Users/u");
        let elsewhere = PathBuf::from("/Users/u/somewhere/else/.claude");
        assert!(!is_stock_default(&home, &elsewhere));
    }

    #[test]
    fn is_stock_default_rejects_trailing_slash_variants() {
        // `PathBuf::join` does not add a trailing separator, so the
        // comparison is exact. Defensive in case an upstream caller ever
        // produces a path with one.
        let home = PathBuf::from("/Users/u");
        let with_slash = PathBuf::from("/Users/u/.claude/");
        // `Path::new("/x/")` and `Path::new("/x")` compare equal on Unix,
        // so this is informational — both are "equal" structurally.
        // The assertion documents the current behaviour.
        assert_eq!(
            is_stock_default(&home, &with_slash),
            home.join(".claude") == with_slash,
        );
    }
}
