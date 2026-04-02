//! Integration tests for `agent-git config --global` (BUG-54).
//!
//! Verifies that `--global` / `-g` read/write `~/.agent-git/config.toml`
//! rather than the per-repo `.agent-git/config.toml`. A synthetic `HOME`
//! (or `USERPROFILE` on Windows) is injected so the tests never touch
//! the developer's real global config.

use std::path::Path;
use std::process::Command;

use assert_cmd::prelude::*;
use tempfile::TempDir;

/// Build a `agent-git` command rooted at `repo` with an overridden home
/// directory (so `~/.agent-git/config.toml` points into `fake_home`).
fn agent-git_with_home(repo: &Path, fake_home: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::cargo_bin("agent-git").expect("built agent-git binary");
    cmd.current_dir(repo);
    cmd.arg("-R").arg(repo);
    // Override the home-directory env vars used by the `dirs` crate.
    #[cfg(unix)]
    cmd.env("HOME", fake_home);
    #[cfg(windows)]
    cmd.env("USERPROFILE", fake_home);
    // Disable global config *reading* for all env-var-driven lookups
    // except when we explicitly test it below.
    for a in args {
        cmd.arg(a);
    }
    cmd
}

/// `agent-git config --global set user.name Alice` must write
/// `~/.agent-git/config.toml` (not the per-repo config) and echo
/// `user.name = Alice`.
#[test]
fn global_set_writes_home_agent-git_config() {
    let repo_dir = TempDir::new().unwrap();
    let fake_home = TempDir::new().unwrap();

    // Initialise a repo so the binary has a valid data-dir in case it
    // tries to locate one (it shouldn't for --global, but be safe).
    agent-git_with_home(
        repo_dir.path(),
        fake_home.path(),
        &["init", repo_dir.path().to_str().unwrap()],
    )
    .assert()
    .success();

    // Write a key to the global config.
    let out = agent-git_with_home(
        repo_dir.path(),
        fake_home.path(),
        &["config", "--global", "set", "user.name", "Alice"],
    )
    .assert()
    .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("user.name = Alice"),
        "expected 'user.name = Alice' in output, got: {stdout}"
    );

    // The file must exist at `<fake_home>/.agent-git/config.toml`.
    let cfg_path = fake_home.path().join(".agent-git").join("config.toml");
    assert!(
        cfg_path.exists(),
        "expected ~/.agent-git/config.toml to be created, but it is absent"
    );

    // The per-repo config must NOT contain the key.
    let repo_cfg_path = repo_dir.path().join(".agent-git").join("config.toml");
    if repo_cfg_path.exists() {
        let content = std::fs::read_to_string(&repo_cfg_path).unwrap();
        assert!(
            !content.contains("Alice"),
            "per-repo config must not contain the global-only value 'Alice'"
        );
    }
}

/// `agent-git config -g get user.name` must read the value written by the
/// previous `--global set`, not from the per-repo config.
#[test]
fn global_get_reads_home_agent-git_config() {
    let repo_dir = TempDir::new().unwrap();
    let fake_home = TempDir::new().unwrap();

    agent-git_with_home(
        repo_dir.path(),
        fake_home.path(),
        &["init", repo_dir.path().to_str().unwrap()],
    )
    .assert()
    .success();

    // Seed the global config directly.
    let home_agent-git = fake_home.path().join(".agent-git");
    std::fs::create_dir_all(&home_agent-git).unwrap();
    std::fs::write(
        home_agent-git.join("config.toml"),
        "[user]\nname = \"GlobalUser\"\n",
    )
    .unwrap();

    // `agent-git config -g get user.name` must return the global value.
    let out = agent-git_with_home(
        repo_dir.path(),
        fake_home.path(),
        &["config", "-g", "get", "user.name"],
    )
    .assert()
    .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.trim() == "GlobalUser",
        "expected 'GlobalUser' from global config, got: {stdout}"
    );
}

/// `agent-git config --global list` must enumerate keys from the global
/// config and succeed even when no per-repo config exists.
#[test]
fn global_list_works_without_per_repo_config() {
    let repo_dir = TempDir::new().unwrap();
    let fake_home = TempDir::new().unwrap();

    agent-git_with_home(
        repo_dir.path(),
        fake_home.path(),
        &["init", repo_dir.path().to_str().unwrap()],
    )
    .assert()
    .success();

    // Seed the global config.
    let home_agent-git = fake_home.path().join(".agent-git");
    std::fs::create_dir_all(&home_agent-git).unwrap();
    std::fs::write(
        home_agent-git.join("config.toml"),
        "[user]\nemail = \"g@example.com\"\n",
    )
    .unwrap();

    let out = agent-git_with_home(
        repo_dir.path(),
        fake_home.path(),
        &["config", "--global", "list"],
    )
    .assert()
    .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("user.email = g@example.com"),
        "expected 'user.email = g@example.com' in global list output, got: {stdout}"
    );
}
