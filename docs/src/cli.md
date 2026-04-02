# CLI reference

`agent-git` is the single entry point. Subcommands wrap repo operations.

## Common subcommands

```bash
agent-git init [path]                     # create .agent-git/ in path (default: cwd)
agent-git ingest <file>                   # add nodes from a file
agent-git retrieve <text> [...]           # query (vector + sparse + graph)
agent-git mcp                             # start the MCP JSON-RPC server over stdio
agent-git mcp --repo ~/notes              # point the MCP server at a specific graph
agent-git http                            # start the HTTP JSON API (loopback by default)
agent-git integrate                       # wire as MCP server in your agent host
agent-git doctor                          # probe embedder + store + config
```

## Inspection

```bash
agent-git stats                # commits, nodes, embeddings, store size
agent-git log [-n N]           # commit history
agent-git cat-file <cid>       # dump a node by CID
agent-git diff <cid> <cid>     # diff two commits
agent-git export               # export as CAR archive
```

## Advanced retrieve flags

```bash
--limit N                 # number of items to return (no limit by default); short: -n
--vector-cap N            # candidate pool from vector lane (default 256)
--graph-expand N          # multi-hop expansion budget
--graph-mode <decay|ppr>  # graph scoring: decay (default) or PPR
--rerank <provider:model> # post-rerank with a model
--summarize               # add community summarization layer
--community-filter        # Leiden community filter; drop low-coverage communities
--explain                 # print per-item lane scores (vector, sparse, graph_expand, rerank)
```

`--explain` prints a `lanes:` line for each result on stdout:

```
lanes: vector=0.8231 sparse=0.6120 graph_expand=0.0000 rerank=0.9104
```

In multi-query mode (`--multi-query`), per-lane scores are not propagated through RRF fusion, so `--explain` notes this inline.

## Blame

`agent-git blame` lists all incoming edges to a node - which agents wrote those edges and in which commit.

```bash
agent-git blame <node-uuid>                    # all incoming edges
agent-git blame <node-uuid> --etype authored   # filter to one edge type
agent-git blame <node-uuid> --first-writer     # show the oldest ancestor commit that introduced each edge
```

`--first-writer` performs a BFS over the operation ancestry chain for each edge and reports the earliest commit that first introduced it. The output header changes from `in_commit` to `first_writer`. Commits with unparseable ancestors produce a stderr warning and are skipped.

## Revert

`agent-git revert <op-cid>` undoes a single committed operation by replaying its inverse.

```bash
agent-git revert <op-cid>
agent-git revert <op-cid> --message "reason for revert"
```

Behavior:

- Reverting an already-reverted op is a no-op.
- Chained reverts work: revert A, then revert the revert of A restores A.
- `DiffEntry::Changed` (node/edge updates) are fully supported: the revert restores the previous value of each changed field.
- Root-op reverts (reverting the very first operation) are supported.

## Ingest flags

```bash
--chunker <auto|paragraph|recursive|sentence_recursive|session|structural>  # chunking strategy (default: auto)
--extractor keybert                            # enable KeyBERT keyphrase extraction
--max-tokens N                                # token budget per chunk (default: 512)
--overlap N                                   # overlap tokens between chunks (default: 32)
--recursive                                   # ingest a directory recursively
```

For complete option lists run `agent-git <subcommand> --help`. Long-form
documentation for each subcommand lives in [guides](./guides/).
