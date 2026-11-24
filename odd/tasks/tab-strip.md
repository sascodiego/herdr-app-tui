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

**S5** — Verbatim: "Vamos a darle una seccion mas destacafa, hoy se nos oega mucho a la top bar y ademas graficamente esta como roto, esta funcional pero no es lo que espero"
The strip must read as a real section, not a floating label: full-width elevated
surface, a `line` hairline, a `TABS` label, and the active tab on wash with a
rust edge.

**S6** — Verbatim: "opcion 1 sellado escribi"
Sealed option: one-row section band, not a two-row header and not per-tab
boxes.

**S7** — Verbatim: "por que verde? no odemos imitar al herdr tui original en las tabs?"
The green underline in the PNG was a capture-helper artifact: raw ANSI carries
`58;2;92;40;16` (`#5c2810`). The strip should follow herdr-app's
`builtin_tabs` (`herdr-app/src/window.rs:4776`): full band surface, padded tab
cells, inactive `muted`, active `foreground` on `raised`, no rust edge, no
underline and no `TABS` label.

**S8** — Verbatim: "sellado con digito en dim"
Keep the Ctrl+N digit visible in `dim` inside each tab cell.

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
| T5 | S5,S6 | parent | pending | done — one-row tab section band |
| T6 | S7,S8 | parent | pending | done — mirror herdr-app builtin_tabs with a dim digit |

## Log

**L1** — 2026-11-24 — Original request, verbatim: "Vamos a rediseñar los tabs. Los vamos a pasar a una barra superior, para que los tabs sean justamente tabs y los sacamos de la sidebar en el modo desktop y debemo spensar como hacemos en el modo mobile"

**L2** — 2026-11-24 — Captures before the change at 180x50, 140x40 and 80x24: the 34-column rail carries `01 AGENTS`, `02 WORKSPACES`, `03 TABS`; no strip exists above the terminal. The mobile three-row band repeats the tab count.

**L3** — 2026-11-24 — User chose one shared strip in both modes, horizontally scrollable on mobile: "dejamos la misma estructura para todo".

**L4** — 2026-11-24 — User changed the shortcut: "Vamos a cambiar el alt+n por ctrl+n". `Ctrl+4` currently quits, so the legacy `Char('4') + CONTROL` quit alias was dropped to free `Ctrl+4`; `Ctrl+\` and `Ctrl+q` remain.

**L7** — 2026-11-24 — T6 done. GREEN: 265 lib + 2 bin tests pass, 1 ignored; clippy and build clean. The green seen in the previous PNG was a capture-helper artifact: raw ANSI carried underline colour `58;2;92;40;16` (`#5c2810`). The strip now follows `herdr-app/src/window.rs:4776`: full-width `panel` band, one-cell inset, padded cells, inactive name in `muted`, active name in `text` on `wash`, no rust edge, no underline, no `TABS` label. The `Ctrl+N` digit stays in `dim`. `tab_at` uses the same inset as the renderer. Desktop and phone PNGs were sent by Telegram with HTTP 200.

**L6** — 2026-11-24 — T5 done. Critique of the captured strip found four defects: P0 no surface region, P0 a lone rust cell with no container, P1 no rule or separation from the desktop header, P1 no gutter on phone, and P2 `1 tab` reading as a count. GREEN: 265 lib + 2 bin tests pass, 1 ignored. The strip now paints a full-width `elevated` band with a `line` underline, a `TABS ` section label in `dim`, one-cell inset for the tab cells, and an active cell on `wash` with a bold name, bright digit and rust underline/edge. `tab_at` subtracts the label width so draw and hit-testing still agree. Test helpers `strip_cells`/`strip_x` keep the shared geometry in one place.

**L5** — 2026-11-24 — T1-T4 done. RED: two input tests for Ctrl digits and the freed `Ctrl+4`; then 24 stale layout tests after the `TABS` panel was removed. GREEN: 265 lib + 2 bin tests pass, 1 ignored; clippy and debug build clean. `Zones.tabs` is one row above the terminal on desktop and between the three-row band and the sheet/terminal on phone. `tab_cells` keeps the active tab in view and `tab_at` shares its geometry for taps; wheel and horizontal drag on the strip move the tab cursor. The phone band no longer repeats the tab count. A `gentle-ai-worker` migrated the stale tests inside `src/tui/view.rs` and `src/tui/mod.rs`; the parent re-ran the full suite, clippy and build. Before/after PNGs were captured at 180x50, 140x40, 80x24 and 40x20 and sent by Telegram with HTTP 200.
