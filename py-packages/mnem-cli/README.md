# agent-git-cli (pip)

Install the `agent-git` CLI via pip:

```bash
pip install agent-git-cli
agent-git --version
```

On first run `agent-git` downloads the correct prebuilt binary for your platform
from the [GitHub release](https://github.com/user/agent-git/releases) and caches
it in `~/.agent-git_cli/`. Subsequent calls run the cached binary directly.

## Supported platforms

| Platform | Architecture |
|---|---|
| Linux | x86_64, aarch64 |
| macOS | arm64 (Apple Silicon), x86_64 (via Rosetta 2) |
| Windows | x86_64 |

## Alternatives

- **Cargo**: `cargo install --locked agent-git-cli --features bundled-embedder`
- **npm**: `npm install -g agent-git-cli`
- **Prebuilt binary**: download from [Releases](https://github.com/user/agent-git/releases)

## Python bindings

For the Python API (`import pyagent-git`), install the companion package:

```bash
pip install agent-git-py
```

---

Part of the [agent-git](https://github.com/user/agent-git) project - Git for AI Agent Knowledge.
