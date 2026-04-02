"""pyagent-git - git for knowledge graphs, with retrieval under a token budget.

The public Python API is re-exported from the compiled Rust extension
(`pyagent-git._agent-git`) so callers write:

    from pyagent-git import Repo, RetrievalResult

`pyagent-git.langchain.Agent-gitRetriever` wraps a `Repo` as a LangChain retriever
for drop-in use with LangChain / LangGraph / LlamaIndex pipelines that
accept any `BaseRetriever`. Install extras to pull the dependency:

    pip install agent-git-py[langchain]
"""

from __future__ import annotations

# Re-export the compiled Rust classes so `from pyagent-git import X` keeps
# working. `_agent-git` is deliberately private; its symbols have no
# backward-compat guarantee when accessed directly.
from pyagent-git._agent-git import (
    Agent-gitError,
    Repo,
    RetrievalResult,
    RetrievedItem,
    Transaction,
)

# NOTE: deliberately NOT imported here:
#   - pyagent-git.langchain  -- pulls langchain-core at import time; only
#                          imported when the user explicitly does
#                          `from pyagent-git.langchain import Agent-gitRetriever`.

__all__ = [
    "Agent-gitError",
    "Repo",
    "RetrievalResult",
    "RetrievedItem",
    "Transaction",
]

# Version is sourced from the Rust package via pyproject.toml; expose
# it here for parity with typical Python packages.
try:
    from importlib.metadata import version as _pkg_version

    __version__ = _pkg_version("agent-git-py")
except Exception:
    # Happens during editable / maturin develop on systems that can't
    # resolve importlib metadata. Non-fatal.
    __version__ = "0.0.0+unknown"
