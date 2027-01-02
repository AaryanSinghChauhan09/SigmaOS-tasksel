# SigmaOS-tasksel

tasksel-compatible task selection: .desc task definitions (Task/Relevance/Section/Description), relevance ordering, task-<name> pseudo-package resolution to apt-get argv, installed-task state

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `tasksel`, `sigmaos-tasksel`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 9 unit tests green; clippy -D warnings clean; fmt clean`
- **Next milestone:** locale .tlx translation loading; debconf tasksel/first preselection model

## Overview

Category: packaging
Kind: library
Language: Rust

`tasksel`-compatible task selection for SigmaOS. Parses Debian-style
`/usr/share/tasksel/tasks/*.desc` task definitions (`Task:`, `Relevance:`,
`Section:`, `Description:` + indented long-description continuations),
orders tasks by relevance, resolves a task to its `task-<name>`
pseudo-package, and produces the `apt-get install`/`remove` argv — the same
mechanism tasksel uses to install task metapackages. Also models the
installed-task state file.

## Usage

```sh
tasksel list [SECTION]     # tasks by relevance, or one section
tasksel show TASK          # full description + pseudo-package
tasksel search QUERY       # match name/description/section
tasksel install TASK...    # print the apt-get argv
tasksel state [FILE]       # show recorded installed-task state
```

Options: `--tasks=DIR` (default `/usr/share/tasksel/tasks`), `--state=FILE`
(default `/var/lib/tasksel/tasksel.state`), `--json`.

## Library

`TaskRegistry::load_desc` / `parse_desc`, `section`, `by_relevance`,
`search`, `render_description`, `apt_argv`, `TaskState`.

## What's next

- Declared next milestone: locale .tlx translation loading; debconf tasksel/first preselection model
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-debtags — tag database tooling
- SigmaOS-apt-rdepends — dependency graph walker
- SigmaOS-dpkg — dpkg status database model

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-tasksel)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
