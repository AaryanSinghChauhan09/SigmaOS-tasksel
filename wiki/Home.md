# SigmaOS-tasksel

tasksel-compatible task selection: .desc task definitions (Task/Relevance/Section/Description), relevance ordering, task-<name> pseudo-package resolution to apt-get argv, installed-task state

## Overview

`SigmaOS-tasksel` — tasksel-compatible task selection: .desc task definitions (Task/Relevance/Section/Description), relevance ordering, task-<name> pseudo-package resolution to apt-get argv, installed-task state. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
