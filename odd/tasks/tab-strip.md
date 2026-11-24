# Tab strip

Objective: move tabs out of the sidebar into a horizontal, scrollable strip
above the content in both desktop and phone layouts, and change tab selection
from Alt+N to Ctrl+N.

Branch: `main` (shared default branch after PR #3). Delivery strategy:
single PR if a PR is later requested. Test runner: `cargo test --all-targets`,
`cargo clippy --all-targets -- -D warnings`, tmux ANSI-to-PNG captures.

## Specs

**S1** — Verbatim: "Vamos a rediseñar los tabs. Los vamos a pasar a una barra superior, para que los tabs sean justamente tabs y los sacamos de la sidebar en el modo desktop y debemo spensar como hacemos en el modo mobile"
Tabs leave the sidebar and become a real top strip in desktop; mobile layout
needs an explicit decision.

**S2** — Verbatim: "Bueno entonces dejamos que las tabs sean scrolleables horizontalmente en mobile y dejamos la misma estructura para todo que te parece?"
One-row horizontal strip in both modes, swipe/wheel scrollable, same tap
targets and digit labels.

**S3** — Verbatim: "Vamos a cambiar el alt+n por ctrl+n"
Tab selection becomes Ctrl+1…9 and Ctrl+0. Alt+Up/Down keeps walking agents.

**S4** — Verbatim: "sellado"
Sealed scope: desktop strip above the terminal, mobile strip below the band,
sidebar reduced to agents and workspaces, Ctrl+N mapping, tests, docs,
captures and commits. Out of scope: search, panel-focus keys, the branch field
(issue #2), push and PR.

## Tasks

| ID | S# | Route | Commit | Status |
| --- | --- | --- | --- | --- |
| T1 | S3 | parent | pending | done — Ctrl+N mapping, conflict with Ctrl+4, docs and tests |
| T2 | S1,S2 | parent | pending | done — zones, renderer and tab target for the strip |
| T3 | S1,S2 | parent | pending | done — remove the TABS panel and stop repeating the tab count |
| T4 | S1,S2,S3 | parent | pending | done — captures, clippy, docs and commits |

## Log

**L1** — 2026-11-24 — Original request, verbatim: "Vamos a rediseñar los tabs. Los vamos a pasar a una barra superior, para que los tabs sean justamente tabs y los sacamos de la sidebar en el modo desktop y debemo spensar como hacemos en el modo mobile"

**L2** — 2026-11-24 — Captures before the change at 180x50, 140x40 and 80x24: the 34-column rail carries `01 AGENTS`, `02 WORKSPACES`, `03 TABS`; no strip exists above the terminal. The mobile three-row band repeats the tab count.

**L3** — 2026-11-24 — User chose one shared strip in both modes, horizontally scrollable on mobile: "dejamos la misma estructura para todo".

**L4** — 2026-11-24 — User changed the shortcut: "Vamos a cambiar el alt+n por ctrl+n". `Ctrl+4` currently quits, so the legacy `Char('4') + CONTROL` quit alias was dropped to free `Ctrl+4`; `Ctrl+\` and `Ctrl+q` remain.

**L5** — 2026-11-24 — T1-T4 done. RED: two input tests for Ctrl digits and the freed `Ctrl+4`; then 24 stale layout tests after the `TABS` panel was removed. GREEN: 265 lib + 2 bin tests pass, 1 ignored; clippy and debug build clean. `Zones.tabs` is one row above the terminal on desktop and between the three-row band and the sheet/terminal on phone. `tab_cells` keeps the active tab in view and `tab_at` shares its geometry for taps; wheel and horizontal drag on the strip move the tab cursor. The phone band no longer repeats the tab count. A `gentle-ai-worker` migrated the stale tests inside `src/tui/view.rs` and `src/tui/mod.rs`; the parent re-ran the full suite, clippy and build. Before/after PNGs were captured at 180x50, 140x40, 80x24 and 40x20 and sent by Telegram with HTTP 200.
