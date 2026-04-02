# agent-git-llm-providers

Text-generation adapters for agent-git (OpenAI chat, Ollama chat) for HyDE, multi-query, and future LLM-in-the-loop features. Sync, TLS-via-rustls, tokio-free.

Provides production adapters for the `TextGenerator` trait defined in
`agent-git-core` (`agent-git_core::llm`). Today's primary user is
`agent-git retrieve --hyde`, which asks the configured LLM to hypothesise an
answer and embeds that answer for denser recall. The planned multi-query /
RAG-Fusion variant shares the same trait, and future features (query
rewriting, answer synthesis, retrieval grading) will build on top of the
same surface. All adapters are sync over `ureq` + rustls, matching the
discipline in `agent-git-embed-providers` and `agent-git-rerank-providers`. API keys
stay in env vars; config only records the env-var name.

```rust
use agent-git_llm_providers::{open, ProviderConfig, OpenAiLlmConfig};

let cfg = ProviderConfig::OpenAi(OpenAiLlmConfig {
    model: "gpt-4o-mini".into,
    ..Default::default
});
let gen = open(&cfg)?;
```

Workspace top: [`../../README.md`](../../README.md).

Licensed under Apache-2.0.
