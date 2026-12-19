# Multi-Model Agentic Architecture

I designed a multi-agent engineering framework that isolates parallel changes in Git worktrees, independently verifies each implementation and enforces merge requirements through deterministic checks.

> Source is private. This repository is the public overview.

## The problem

Parallel agents are fast and unreliable in the same breath. They overwrite each other's files, merge work nobody verified, forget decisions made last week, and drift from the rules a team agreed on.

## How it works

```mermaid
flowchart LR
  T[Task card] --> W[Worker agent<br/>isolated worktree]
  W --> V[Verify agent<br/>drives the real app]
  V --> E[Evidence file<br/>pass / fail: why]
  E --> G{Merge gate}
  G -- pass --> M[main]
  G -- fail --> W
  M --> R[(Decision memory<br/>tasks · findings · rules)]
  R --> T
```

- **One job per file.** A small entry file only routes; always-on rules stay short; workflows and skills load only when needed, which limits the context each agent loads.
- **Deterministic merge gate.** A script, not a model, decides: it reads the verifier's evidence file and blocks anything without a written `pass`.
- **Guard rails in code.** Host locks, network blocks on Git remotes, human-only approval on security-sensitive paths, and a regression ratchet that only lets violation counts go down.
- **Memory that can be searched and cited.** Every task, finding, rule and decision is one file with a stable id. A SQLite full-text index (BM25) finds them in under a second, with optional embedding search merged by reciprocal rank fusion. No vector database server.
- **Independent verification.** A fresh verifier evaluates the implementation independently, using a different model when available.

## Results

I run up to 10 AI agents at once, and none of them gets to grade its own work.

- 44 releases in 9 days (14 on the busiest day), 0 rollbacks
- 90% better workflow efficiency
- 227 automated tests
- Checks cut from 4 minutes to 1 minute 15 seconds
- 72.5% of bugs caught before release, including race conditions and buffer overflows
- 4 defective branches blocked before merge

## Built on

Python standard library · SQLite FTS5 · Git worktrees and hooks · MCP · GitHub Actions

Ideas borrowed and credited in the source: the "make the codebase and its checks trustworthy, verify everything, then add agents" approach, and [ICM-Architect](https://github.com/RinDig/icm-architect)'s folder-as-architecture method.

## Try it: the merge gate in Rust

[`examples/merge-gate`](examples/merge-gate) is a self-contained Rust model of the gate's decision rules on synthetic data: verifier verdict, file-scope bounds, the banned-pattern ratchet and trust limits. No model is involved, so the same change always gets the same verdict.

```text
$ cargo run
T-012 — worker stays inside the card
  MERGE

T-012 — worker edits a file it was not given
  REJECT: bounds: src/billing/invoice.rs is outside T-012
```

`cargo test` runs 7 tests covering every rule. CI runs formatting, Clippy, the tests and the demo on each change.
