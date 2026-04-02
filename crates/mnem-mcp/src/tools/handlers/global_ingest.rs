//! Handler for `agent-git_global_ingest` - ingest source files into the global anchor graph.
//!
//! Opens `~/.agent-gitglobal/.agent-git/` and runs the standard ingest pipeline against it.
//! Unlike `agent-git_ingest` (which operates on whatever repo the MCP server is pointed at),
//! this tool always targets the global graph regardless of server configuration.

use crate::server::Server;
use anyhow::Result;
use serde_json::Value;

pub(in crate::tools) fn global_ingest(server: &mut Server, args: Value) -> Result<String> {
    let global_data = super::global_dir().join(".agent-git");
    if !global_data.is_dir() {
        return Ok(
            "agent-git_global_ingest: global graph not found at ~/.agent-gitglobal/.agent-git/. \
             Run `agent-git integrate` then `agent-git init` to create it.\n"
                .to_string(),
        );
    }
    let allow_labels = server.allow_labels;
    let repo = super::open_global_repo(server, &global_data)?;
    super::ingest::ingest_impl(repo, &global_data, allow_labels, args)
}
