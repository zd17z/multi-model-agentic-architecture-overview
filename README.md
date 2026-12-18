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

18 consecutive verified changes with zero reverts, four defective branches blocked before merge, and three race-condition or buffer-overflow defects identified.

## Built on

Python standard library · SQLite FTS5 · Git worktrees and hooks · MCP · GitHub Actions

Ideas borrowed and credited in the source: the "make the codebase and its checks trustworthy, verify everything, then add agents" approach, and [ICM-Architect](https://github.com/RinDig/icm-architect)'s folder-as-architecture method.
