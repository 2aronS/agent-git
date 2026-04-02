# agent-git mcp

Model Context Protocol server for agent-git - the AI-native, local-first memory substrate for agents.

Ships the `agent-git mcp` binary, which speaks MCP JSON-RPC 2.0 over stdio. Any
MCP-aware host (Claude Desktop, Cursor, Windsurf, Claude Code, custom
clients) can point at it and agent-git's tools show up: `agent-git_stats`,
`agent-git_schema`, `agent-git_search`, `agent-git_vector_search`, `agent-git_retrieve`,
`agent-git_get_node`, `agent-git_traverse`, `agent-git_commit`, `agent-git_resolve_or_create`,
`agent-git_recent`. Every response carries `_meta` with `bytes`,
`latency_micros`, and `tokens_estimate` so the caller can reason about the
cost of its own calls; writes propagate `agent_id` and `task_id` into commit
and operation metadata so provenance stays queryable.

```bash
agent-git mcp --repo ./my-agent-git-repo
# or
Agent-git_REPO=./my-agent-git-repo agent-git mcp
```

Workspace top: [`../../README.md`](../../README.md). MCP guide:
[`../../docs/guide/mcp.md`](../../docs/guide/mcp.md).

Licensed under Apache-2.0.
