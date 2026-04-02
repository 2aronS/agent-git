# agent-git-extract

Extraction strategies for agent-git ingest pipelines.

Provides keyword extraction (KeyBERT-style cooccurrence) and LLM-assisted
extraction traits used by `agent-git-ingest`. Trust filters live here too:
each extracted entity carries provenance + a confidence score so the
ingest layer can drop low-trust noise before it reaches the graph.

Part of [agent-git](https://github.com/user/agent-git): versioned, mergeable,
content-addressed knowledge graph for AI agent memory.

## License

Apache-2.0.
