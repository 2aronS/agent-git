//! `agent-git completions <shell>` - emit a shell completion script to
//! stdout.
//!
//! The shell parameter is any variant supported by `clap_complete`:
//! bash, zsh, fish, powershell, elvish. Pipe the output into the
//! appropriate config directory for your shell:
//!
//! ```text
//! # bash
//! agent-git completions bash > ~/.local/share/bash-completion/completions/agent-git
//!
//! # zsh  (first-time setup: `mkdir -p ~/.zsh/completions` and add it to $fpath)
//! agent-git completions zsh > ~/.zsh/completions/_agent-git
//!
//! # fish
//! agent-git completions fish > ~/.config/fish/completions/agent-git.fish
//!
//! # powershell (append to your $PROFILE)
//! agent-git completions powershell >> $PROFILE
//! ```
//!
//! The generator reuses the same `Cli` derive that drives the main
//! binary, so `agent-git --help` and the completion script can never drift.

use std::io::{self, Write};

use clap::CommandFactory;
use clap_complete::Shell;

use super::*;

/// Args for the `completions` subcommand.
#[derive(clap::Args, Debug)]
#[command(after_long_help = "\
Examples:
  agent-git completions bash > ~/.local/share/bash-completion/completions/agent-git
  agent-git completions zsh > ~/.zsh/completions/_agent-git
  agent-git completions fish > ~/.config/fish/completions/agent-git.fish
  agent-git completions powershell >> $PROFILE
  agent-git completions elvish > ~/.config/elvish/lib/agent-git.elv
")]
pub(crate) struct Args {
    /// Target shell: bash | zsh | fish | powershell | elvish.
    #[arg(value_enum)]
    pub shell: Shell,
}

pub(crate) fn run(args: Args) -> Result<()> {
    // `clap_complete::generate` writes to a `Write` sink and uses the
    // main CLI's `Command` metadata so the script we emit matches the
    // binary byte-for-byte. Binary name is "agent-git", matching
    // `#[command(name = "agent-git")]` on the top-level `Cli` derive.
    //
    // We render into a `Vec<u8>` first so a broken pipe on stdout
    // (e.g. `agent-git completions bash | head`) fails gracefully at the
    // copy-to-stdout step rather than panicking inside clap_complete's
    // `expect("failed to write completion file")`.
    let mut cmd = crate::Cli::command();
    let mut buf: Vec<u8> = Vec::with_capacity(64 * 1024);
    clap_complete::generate(args.shell, &mut cmd, "agent-git", &mut buf);
    match io::stdout().write_all(&buf) {
        Ok(()) => Ok(()),
        // Broken pipe is a normal termination signal when the downstream
        // consumer (a pager, `head`, `tee` closed early) went away.
        // Swallow it; surfacing as an error only confuses scripts.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e.into()),
    }
}
