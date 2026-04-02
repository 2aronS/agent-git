# agent-git-cli

**Git for AI Agent Knowledge.** A persistent, versioned knowledge layer for AI agents.

## Install

```bash
npm install -g agent-git-cli
```

Or with bundled embedder (recommended):

```bash
cargo install --locked agent-git-cli --features bundled-embedder
```

## Quick Start

```bash
# Initialize a new memory graph
agent-git init

# Add a memory node
agent-git add node --label Person --summary "Alice works at Acme"

# Query your memory
agent-git retrieve "who works at Acme"
```

## MCP Server

Wire agent-git into Claude Desktop, Cursor, or any MCP client:

```bash
agent-git mcp --repo /path/to/your/project
```

Then configure your client to connect via stdio to the `agent-git mcp` command.

## HTTP API

Start the HTTP server:

```bash
agent-git http --bind 127.0.0.1:9876 --repo /path/to/project
```

Then query via REST:

```bash
curl -X POST http://127.0.0.1:9876/v1/retrieve \
  -H "Content-Type: application/json" \
  -d '{"text": "your query", "budget": 500}'
```

## Docs

- [CLI Reference](https://github.com/user/agent-git/blob/main/docs/src/cli.md)
- [MCP Integration](https://github.com/user/agent-git/blob/main/docs/src/mcp.md)
- [Configuration](https://github.com/user/agent-git/blob/main/docs/src/configuration.md)

## License

Apache-2.0