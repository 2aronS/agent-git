# agent-git-ner-providers

NER provider adapters for agent-git. Ships `RuleNer` (heuristic, zero-dependency) and `NullNer`.

Provides implementations of the `Ner` trait used by `agent-git-ingest` during entity extraction.
`RuleNer` applies a fast regex-based rule set to tag person, organization, and location spans.
`NullNer` is a no-op pass-through used when entity extraction is disabled.

Part of the [agent-git](https://github.com/user/agent-git) workspace: Git for AI Agent Knowledge.

<!-- small -->
