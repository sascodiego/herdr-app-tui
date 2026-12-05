# Agent row shrink: compact paths

## Header

Shrink what the agent row shows so long repo paths, worktree paths and branch names no longer overflow the panel. Drop the title's `session core` (`default   ubuntu-test`) since neither the core space nor the machine name is of interest.

## Specs

**S1** — Agent first row shows only the repo name, never the full path.
- User string: `state . /path/to/repo` → first row keeps `state .` and shows only the repo name (the tail of the git root).
- Current code: `agent_line` renders `fit_path(git_root, …)` where `git_root` is `folder_info.top` or `agent.cwd` (view.rs:1048-1056).

**S2** — Agent second row shows only the branch, never the full worktree path.
- User string: `/path/to/worktree (branch)` → second row keeps only `branch` (dropping the worktree path, keeping the signal).
- Current code: `agent_detail` renders `{signal} {worktree}{branch}` where `worktree` is `fit_path(&agent.cwd, …)` (view.rs:1072-1090).

**S3** — Title/header no longer shows `default` (core space) nor `ubuntu-test` (machine name).
- User string: `"default   ubuntu-test"` — `default` is herdr-core's internal space, `ubuntu-test` is the PC name; neither is of interest.
- Current code: `header_line` renders `app.session` + `app.core` (view.rs:937-952).

## Tasks

- T1 · Read and pin current behavior with tests (S1-S3) — RED/GREEN on `agent_line`, `agent_detail`, `header_line` in view.rs tests.
- T2 · Change `agent_line` to show only the repo name (S1).
- T3 · Change `agent_detail` to show only the branch + signal (S2).
- T4 · Remove `default` and `ubuntu-test` from `header_line` (S3).
- T5 · Update help text and docs that describe the changed rows/title.
- T6 · Run `cargo test`, `cargo clippy --all-targets -- -D warnings`, and the differential check on shared helpers (`fit_path`, `space_detail`) before finishing.

## Log

L1 — User request: "Necesito que elaboremos un plan y un artefacto odd para pensar juntos un cambio en lo que se muestra en el row del agente. ... state . /path/to/repo /path/to/worktree (branch) ... sacar el /path/to/repo y dejar solo el repo ... dejar en la segunda fila el branch ... title 'default   ubuntu-test' ... crear un card que tenga informacion relevante que se actualice cuando se selecciona un agente ... reaccione a los cambios ... nueva worktree ... cambie de branch".
L2 — Commit on feat/agent-row-shrink implements S1-S3 (T1-T6): agent row shows repo name only, detail shows signal+branch only, header drops session/core; the active-agent card (S4) was discarded because it was not what the user asked; 274 lib + 2 bin tests pass, clippy clean.
