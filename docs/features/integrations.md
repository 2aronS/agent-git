# Integrations

agent-git exposes the same retrieval engine through four interfaces. Pick whichever fits your stack - they all hit the same graph.

## MCP (Model Context Protocol)

The primary agent interface. `agent-git integrate` wires the MCP server into your agent host automatically.

```bash
agent-git integrate                  # auto-detect and configure all installed hosts
agent-git integrate claude-code      # wire a specific host
```

Supported hosts: Claude Code, Claude Desktop, Cursor, Continue, Zed, Gemini CLI. Any other MCP-aware host works via a manual `mcpServers` entry.

The MCP server exposes 22 native tools prefixed `agent-git_` - retrieve, commit, ingest, traverse, tombstone, global graph access, and more. Full reference: [`docs/src/mcp.md`](../src/mcp.md).

## CLI

The `agent-git` binary covers everything the MCP tools expose, plus administrative commands (branch, merge, diff, export, import, reindex). Good for scripts, CI pipelines, and interactive exploration.

```bash
agent-git retrieve "query"
agent-git commit --message "session findings"
agent-git push
```

Full reference: [`docs/src/cli.md`](../src/cli.md).

## HTTP

A JSON API for services that call agent-git directly rather than through an agent host.

```bash
agent-git http serve   # starts on loopback by default
```

## Python

`agent-git-py` (PyO3 bindings) for reading and writing a graph directly from Python without the CLI binary.

```bash
pip install agent-git-py
```

Full API: [`crates/agent-git-py/README.md`](../../crates/agent-git-py/README.md).

## See also

- [agent-git integrate guide](../src/guides/integrate.md)
- [MCP tool reference](../src/mcp.md)
- [CLI reference](../src/cli.md)
