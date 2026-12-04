//! Where the client keeps its configuration and its local metrics history.
//!
//! Resolution order for the configuration file:
//!
//! 1. `--config <path>` on the command line;
//! 2. the `CODE_MONITOR_CLIENT_CONFIG` environment variable;
//! 3. `./client-config.toml`, if it already exists (layout used up to 0.2.x);
//! 4. the per-user default: `$XDG_CONFIG_HOME/code-monitor/client-config.toml`
//!    (falling back to `~/.config/code-monitor/`) on Linux and macOS, and
//!    `%APPDATA%\code-monitor\client-config.toml` on Windows.
//!
//! The metrics history (`code-monitor.db`) lives next to the configuration
//! file, so `monitor-client` shows the same servers and the same history no
//! matter which directory it is started from.

use std::path::{Path, PathBuf};

/// Environment variable that overrides the configuration file location.
pub const CONFIG_ENV: &str = "CODE_MONITOR_CLIENT_CONFIG";
/// File name of the configuration, both in the legacy and the default location.
pub const CONFIG_FILE: &str = "client-config.toml";
/// File name of the local metrics history.
pub const STORAGE_FILE: &str = "code-monitor.db";
/// Log file used while the dashboard owns the terminal.
pub const LOG_FILE: &str = "client.log";
const APP_DIR: &str = "code-monitor";

/// Resolve the configuration file path from the explicit flag, the
/// environment and the filesystem. Pure: it never creates anything.
pub fn resolve_config_path(
    explicit: Option<&Path>,
    env_value: Option<&str>,
    cwd_legacy_exists: bool,
    user_config_dir: Option<&Path>,
) -> PathBuf {
    if let Some(path) = explicit {
        return path.to_path_buf();
    }
    if let Some(value) = env_value.filter(|v| !v.trim().is_empty()) {
        return PathBuf::from(value);
    }
    if cwd_legacy_exists {
        return PathBuf::from(CONFIG_FILE);
    }
    match user_config_dir {
        Some(dir) => dir.join(APP_DIR).join(CONFIG_FILE),
        // No home directory at all (minimal containers): keep the old behaviour.
        None => PathBuf::from(CONFIG_FILE),
    }
}

/// The per-user configuration directory for this platform, if one can be found.
pub fn user_config_dir() -> Option<PathBuf> {
    let non_empty = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    if cfg!(windows) {
        return non_empty("APPDATA").map(PathBuf::from);
    }
    non_empty("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| non_empty("HOME").map(|home| PathBuf::from(home).join(".config")))
}

/// Configuration path for this run. When the per-user default is chosen, its
/// directory is created (owner-only on Unix) so the first save succeeds.
pub fn config_path(explicit: Option<&Path>) -> std::io::Result<PathBuf> {
    let env_value = std::env::var(CONFIG_ENV)
        .ok()
        .filter(|v| !v.trim().is_empty());
    let path = resolve_config_path(
        explicit,
        env_value.as_deref(),
        Path::new(CONFIG_FILE).exists(),
        user_config_dir().as_deref(),
    );
    // Only the per-user default gets its directory created; a path the user
    // chose explicitly must already have a parent, as before.
    if explicit.is_none() && env_value.is_none() {
        ensure_parent_dir(&path)?;
    }
    Ok(path)
}

/// Metrics history path that belongs to a given configuration file.
pub fn storage_path_for(config_path: &Path) -> PathBuf {
    sibling(config_path, STORAGE_FILE)
}

/// Dashboard log file that belongs to a given configuration file.
pub fn log_path_for(config_path: &Path) -> PathBuf {
    sibling(config_path, LOG_FILE)
}

fn sibling(config_path: &Path, name: &str) -> PathBuf {
    match config_path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join(name),
        _ => PathBuf::from(name),
    }
}

fn ensure_parent_dir(path: &Path) -> std::io::Result<()> {
    let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) else {
        return Ok(());
    };
    if dir.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(dir)?;
    // The directory holds server access tokens: keep it to its owner.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_flag_wins_over_everything() {
        let path = resolve_config_path(
            Some(Path::new("/srv/cm.toml")),
            Some("/env/cm.toml"),
            true,
            Some(Path::new("/home/u/.config")),
        );
        assert_eq!(path, PathBuf::from("/srv/cm.toml"));
    }

    #[test]
    fn environment_wins_over_legacy_and_default() {
        let path = resolve_config_path(
            None,
            Some("/env/cm.toml"),
            true,
            Some(Path::new("/home/u/.config")),
        );
        assert_eq!(path, PathBuf::from("/env/cm.toml"));
    }

    #[test]
    fn blank_environment_is_ignored() {
        let path = resolve_config_path(None, Some("  "), false, Some(Path::new("/h/.config")));
        assert_eq!(
            path,
            PathBuf::from("/h/.config/code-monitor/client-config.toml")
        );
    }

    #[test]
    fn existing_legacy_file_in_cwd_keeps_working() {
        let path = resolve_config_path(None, None, true, Some(Path::new("/home/u/.config")));
        assert_eq!(path, PathBuf::from(CONFIG_FILE));
    }

    #[test]
    fn default_is_the_per_user_directory() {
        let path = resolve_config_path(None, None, false, Some(Path::new("/home/u/.config")));
        assert_eq!(
            path,
            PathBuf::from("/home/u/.config/code-monitor/client-config.toml")
        );
    }

    #[test]
    fn without_a_home_falls_back_to_cwd() {
        assert_eq!(
            resolve_config_path(None, None, false, None),
            PathBuf::from(CONFIG_FILE)
        );
    }

    #[test]
    fn history_lives_next_to_the_config() {
        assert_eq!(
            storage_path_for(Path::new("/home/u/.config/code-monitor/client-config.toml")),
            PathBuf::from("/home/u/.config/code-monitor/code-monitor.db")
        );
        // Legacy layout: both files in the current directory, as before.
        assert_eq!(
            storage_path_for(Path::new(CONFIG_FILE)),
            PathBuf::from(STORAGE_FILE)
        );
        assert_eq!(
            log_path_for(Path::new("/c/code-monitor/client-config.toml")),
            PathBuf::from("/c/code-monitor/client.log")
        );
    }

    #[test]
    fn creates_missing_parent_owner_only() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("a/b/client-config.toml");
        ensure_parent_dir(&path).unwrap();
        assert!(path.parent().unwrap().is_dir());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(path.parent().unwrap())
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o700);
        }
        // Existing directory and bare file names are no-ops.
        ensure_parent_dir(&path).unwrap();
        ensure_parent_dir(Path::new(CONFIG_FILE)).unwrap();
    }
}
