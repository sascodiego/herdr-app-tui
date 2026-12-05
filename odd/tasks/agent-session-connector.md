# Agent session connector

Read Gentle Shell desktop snapshots, match them to herdr-core terminals, and normalize worktree facts for the TUI.

## Specs

- S1: "es un cinectir a esa info y nosotros la consumimos desde el conector que matchea y nkrmaliza"
- S2: "Y como sabes que agente usa que sesion?" — answer: match `identity.pid` to the core terminal's `foreground.pid`.
- S3: "debe ser extensible" — a snapshot source is per agent kind; unknown agents fall back to `git_worktree`.
- S4: "si no existe (por ejemolo sinesta seleccionada una terminal vacia) no debe romper no fallar la tui" — missing dir, empty file, corrupt JSON, dead pid: all fall back silently.
- S5: "no tiene que recorrer todo el json que es todos los mensajes de la sesion en busca del register de worktree de gentle-pi" — read `desktop/sessions/<sessionId>.json`, never the session transcript.
- S6: "debe ser extensible" — claude not imported yet, so the connector is a trait-like source; adding an agent kind does not change the consumer.
- S7: Sealed plan: new `src/tui/agent_session.rs`; tests inline; integrate in `src/tui/app.rs` and `src/tui/mod.rs`; one line in `AGENTS.md`; fallback to `git_worktree::resolve_worktree` keeps current behavior; no changes to herdr-core, herdr-app, JSONL, CLI, inbox/outbox, publishing.

## Tasks

- T1 · S1-S7 · inline · add this document and its Engram mirror — no commit
- T2 · S4-S5 · inline · test RED for snapshot fixtures (valid pid, dead pid, corrupt JSON, missing dir, other pid)
- T3 · S1-S2-S5 · inline · implement `src/tui/agent_session.rs`: discover agent dirs, read snapshot defensively, match by pid, normalize
- T4 · S1-S3-S6-S7 · inline · add `foreground.pid` to `app::Terminal`, integrate the connector into `update_agent_worktrees()` with git fallback; refresh in `mod.rs`
- T5 · S7 · inline · document the module in `AGENTS.md`
- T6 · S4-S7 · inline · run `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, plus a differential check of the git fallback

## Log

L1: "dale, sellado" — sealed plan for the desktop-feed connector, following "Bien, esa es la imolementacion que necesito, es un cinectir a esa info y nosotros la consumimos desde el conector que matchea y nkrmaliza"

L2: Evidence — the agent's tools are denied `~/.gentle-shell/agent/desktop/sessions`; the TUI process reads it. Snapshot schema `gentle-shell.desktop-feed/v1`; join `identity.pid` ↔ core `foreground.pid`. The core has no `agent_session` field (`hc connect` verified).

L3: Implementation — T2 RED (6 tests, 1 failing), T3-T5 GREEN. `cargo check`, `cargo test` (287 passed, 1 ignored), `cargo clippy --all-targets -- -D warnings` all clean. Fallback differential pinned by `an_agent_without_a_snapshot_keeps_the_git_fallback`.

L4: Incident — during the work the checkout switched from `feat/agent-row-shrink` to `main` (HEAD 5f9f20a) from outside this session. Unrelated untracked files (`herdr-tui`, `last.session`) were left untouched. No commit was made.

L5: Live probe — no `desktop/sessions` dir exists in either agent dir; plain `pi` publishes no desktop feed. Decision: own mechanism instead.

L6: "todo el cldigo debe ewtar en este repo y si vamos a meter algo en pi debe ser sincronizable desde nuestro bin"

L7: "Si se intenta instalar cuandl ya esta instalado el hook no debe duplicarlo, debe reemolazsrlo (por actualizaciones)"

L8: "dale, sellado" — second sealed plan: `--register` + `--install-hook` in this binary, generated pi hook from `assets/herdr_tui_register.ts`, session registry at `~/.pi/agent/herdr/sessions/<sessionId>.json`, deterministic last-explicit worktree from the session JSONL.

T1 · done · no commit
T2 · done · no commit
T3 · done · no commit
T4 · done · no commit
T5 · done · no commit
T6 · done · no commit
T7 · done · no commit
T8 · done · no commit
T9 · done · no commit
T10 · done · no commit
T11 · done · no commit
T12 · done · no commit
T13 · done · no commit
T14 · done · no commit

L9: Phase 2 verified — `cargo check`, `cargo test` (293+4 passed, 1 ignored), `cargo clippy --all-targets -- -D warnings` clean. Live: `--install-hook` twice left exactly one file (second: "already current") with `BIN` pointing at the real binary; `--register` with t1v's real JSONL wrote the registration and the deterministic last explicit worktree resolved to `/src/worktrees/app/feat-webcams-uy-ar`.
