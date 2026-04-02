//! How to spawn the `agent-git` binary from Rust and capture its output.
//!
//! Many integration builders (build scripts, AI-agent shims, custom
//! wrappers) don't want to depend on the library surface of
//! `agent-git-core` directly; they want the friendly, stable `agent-git` CLI as
//! a subprocess and a way to feed it flags + parse its stdout.
//!
//! This example shows the pattern: locate the freshly-built binary,
//! invoke it with `--help`, and print the first few lines. Under
//! `cargo run --example shell_integration -p agent-git-cli` the binary is
//! at `target/debug/agent-git[.exe]` next to the example. In production
//! the caller should resolve it via `$PATH` or pass an absolute path
//! the operator supplied.
//!
//! See also:
//! - `docs/guide/cli.md` - user-facing command reference.
//! - `docs/guide/installation.md` - how to get `agent-git` on `$PATH`.
//! - `agent-git completions <shell>` - bash/zsh/fish/powershell/elvish.
//!
//! Run:
//! ```console
//! cargo run --example shell_integration -p agent-git-cli
//! ```

use std::path::PathBuf;
use std::process::Command;

fn locate_agent-git() -> PathBuf {
    // `cargo run --example` drops examples alongside the primary
    // binary, so resolving "../agent-git[.exe]" from the current exe's
    // directory is the reliable Windows + POSIX trick.
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let exe = std::env::current_exe().expect("current_exe");
    exe.parent()
        .expect("examples/ parent")
        .parent()
        .expect("debug/ parent")
        .join(format!("agent-git{ext}"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent-git = locate_agent-git();
    if !agent-git.exists() {
        eprintln!(
            "error: {} not found. Run `cargo build -p agent-git-cli` before this example.",
            agent-git.display()
        );
        std::process::exit(1);
    }
    println!("locating agent-git at: {}", agent-git.display());

    // `agent-git --help` is a harmless, read-only call. No repo required.
    let output = Command::new(&agent-git).arg("--help").output()?;
    if !output.status.success() {
        eprintln!(
            "agent-git --help failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::process::exit(1);
    }
    let help = String::from_utf8_lossy(&output.stdout);
    println!("---- agent-git --help (first 6 lines) ----");
    for line in help.lines().take(6) {
        println!("{line}");
    }
    println!("---- ...");
    println!("OK");
    Ok(())
}
