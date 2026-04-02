# Quickstart

Five minutes from zero to retrieve.

## 1. Install

```bash
cargo install --locked agent-git-cli
```

(See [Install](./install.md) for other platforms.)

## 2. Initialise a repo

```bash
mkdir my-graph && cd my-graph
agent-git init
```

This creates `.agent-git/` with default config (bundled ONNX embedder, redb store).

## 3. Ingest

```bash
agent-git ingest README.md
agent-git ingest docs/ --recursive
agent-git ingest --text "the cat sat on the mat"
```

## 4. Retrieve

```bash
agent-git retrieve "what does this project do"
agent-git retrieve "what is X" --limit 5
```

## 5. Serve over HTTP (optional)

```bash
agent-git http --repo .        # bind 127.0.0.1:9876
curl http://127.0.0.1:9876/v1/retrieve -d '{"text": "what does this do"}'
```

## 6. Wire into Claude / Cursor (optional)

```bash
agent-git integrate
```

Adds an MCP server entry to your client config; subsequent agent turns can
call `agent-git_retrieve` and `agent-git_ingest` natively.

## Next steps

- [CLI reference](./cli.md) for every flag.
- [MCP server](./mcp.md) for agent integrations.
- [Embedding providers](./guides/embed-providers.md) for switching between ONNX, Ollama, OpenAI, and Cohere.
