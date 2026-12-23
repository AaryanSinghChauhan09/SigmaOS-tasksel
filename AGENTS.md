# AGENTS.md — SigmaOS-tasksel

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- tasksel-compatible `.desc` parser: `Task:`/`Relevance:`/`Section:`/
  `Description:` fields, indented long-description continuations,
  `${section}`/`${relevance}` placeholder expansion.
- Tasks resolve to `task-<name>` pseudo-packages; `apt_argv` emits the
  `apt-get install`/`remove` argv tasksel would run.
- `TaskState` models the installed-task state file (one name per line,
  `#` comments).

## Repository Skill

- Read `.agents/skills/sigmaos-tasksel-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
