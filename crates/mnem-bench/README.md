# agent-git-bench

Benchmark harness for agent-git. Ships the runner, dataset cache,
LongMemEval / LoCoMo / ConvoMem / MemBench / hybrid-v4 scorers, the
cpu-local agent-git adapter, the bundled ONNX MiniLM-L6-v2 embedder, and
the `agent-git bench` interactive TUI.

## Status

- 6 benches: LongMemEval, LoCoMo, ConvoMem, MemBench (simple-roles +
  highlevel-movie), LongMemEval-hybrid-v4. All shipped, end-to-end.
- Adapter: in-process `agent-git` (`Repo::open_in_memory`).
- Run mode: cpu-local (single-threaded, in-process).
- Embedders: ONNX MiniLM (default, bundled, matches headline numbers)
  and bag-of-tokens (offline / CI fallback).

See ``
for the design rationale.

## Quickstart

```bash
agent-git bench               # interactive TUI
agent-git bench list          # JSON of available benches
agent-git bench fetch longmemeval    # cache LongMemEval (~264 MB, HF)
agent-git bench fetch locomo         # cache LoCoMo (~3 MB, GitHub raw)
agent-git bench fetch                # fetch every bench
agent-git bench run --benches longmemeval --with agent-git --mode cpu-local --out ./out
agent-git bench results ./out        # re-render RESULTS.md
```

## Smoke test

```bash
cargo run --example smoke -p agent-git-bench
```

A 5-question LongMemEval canary against a synthetic in-process
agent-git repo. Exits non-zero if `recall@5 == 0`.
