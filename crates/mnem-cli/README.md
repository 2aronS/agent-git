# agent-git-cli

Command-line interface for agent-git - Git for AI Agent Knowledge.

Ships the `agent-git` binary: the Git-shaped porcelain that most users reach for
first. The binary walks up to the nearest `.agent-git/` like `git` does, and
persists defaults in `config.toml` so common retrieve knobs can be set once
and forgotten.

```bash
agent-git init
agent-git add node --summary "Alice lives in Berlin and works at Globex"
agent-git retrieve "Alice Berlin" --limit 10
```

Workspace top and full quickstart: [`../../README.md`](../../README.md),
[`../../docs/src/quickstart.md`](../../docs/src/quickstart.md).

Licensed under Apache-2.0.
