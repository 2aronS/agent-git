# MCP server

agent-git implements the [Model Context Protocol](https://modelcontextprotocol.io)
over stdio. Drop it into any MCP client (Claude Desktop, Cursor, Zed, custom).

## Install

```bash
agent-git integrate              # auto-detect installed hosts and wire everything
agent-git integrate claude-code  # wire a specific host
```

For manual registration in any MCP client:

```json
{
  "mcpServers": {
    "agent-git": {
      "command": "agent-git",
      "args": ["mcp", "--repo", "/path/to/your-graph"]
    }
  }
}
```

## Tools exposed

| Tool | Purpose |
|------|---------|
| `agent-git_stats` | Repo overview: op-head, head commit, ref summary, known labels |
| `agent-git_schema` | List every node label and edge label in the current commit |
| `agent-git_search` | Exact property-match search with optional outgoing-edge expansion |
| `agent-git_get_node` | Fetch a single node by UUID (full props, content size, outgoing edge count) |
| `agent-git_traverse` | One-hop neighbour walk from a start node via named edge labels |
| `agent-git_incoming_edges` | List all edges pointing to a node (reverse lookup); equivalent to `agent-git blame` in the CLI |
| `agent-git_list_nodes` | Enumerate nodes at head, optionally filtered by label |
| `agent-git_list_tags` | List all named tags in the repository |
| `agent-git_retrieve` | Hybrid retrieval: vector + sparse + graph, fused via min-max convex combination or RRF |
| `agent-git_commit` | Add nodes and/or edges as a single commit |
| `agent-git_commit_relation` | Resolve-or-create subject + object + edge in one call |
| `agent-git_resolve_or_create` | Find-or-create a node by a primary-key property |
| `agent-git_recent` | Walk the op-log backwards (last N operations) |
| `agent-git_vector_search` | Cosine nearest-neighbour search over stored embeddings |
| `agent-git_delete_node` | Hard-remove a node from the current head |
| `agent-git_tombstone_node` | Soft-delete (forget) a node; subsequent retrieves exclude it |
| `agent-git_ingest` | Ingest a file or inline text as Doc + Chunk + Entity subgraph |
| `agent-git_global_retrieve` | Semantic search on the global graph (`~/.agent-gitglobal/.agent-git/`) only |
| `agent-git_global_ingest` | Ingest a file or inline text into the global graph |
| `agent-git_global_tombstone_node` | Soft-delete a node in the global graph; parallel to `agent-git_tombstone_node` |
| `agent-git_global_add` | Write nodes/edges directly to the global graph |
| `agent-git_community_summarize` | Extractive centroid + MMR summarizer over a set of node UUIDs (`summarize` feature) |

## Notes

- The server runs **in-process**: no separate daemon, no port to manage.
- Embedder is bundled (MiniLM-L6-v2, ONNX). No network calls unless you wire one.
- **Local vs global**: `agent-git_retrieve` searches the repo the server is pointed at. `agent-git_global_retrieve` always searches `~/.agent-gitglobal/.agent-git/` regardless of `--repo`.
- For the full field-level schema of each tool, run `agent-git mcp --list-tools` or inspect [`crates/agent-git-mcp/src/tools/descriptions.rs`](../../crates/agent-git-mcp/src/tools/descriptions.rs).
