# Alt+num tab selection

Objective: add Alt+1..9 and Alt+0 bindings to select a tab by visible index,
matching the existing Ctrl+num behavior. Branch: `hotkeys` → `main` (PR #5).
Delivery strategy: single PR. Test runner: `cargo test --all-targets`,
`cargo clippy --all-targets -- -D warnings`.

## Specs

**S1** — Verbatim from PR #5 body: "Alt+1..9 and Alt+0 now select the
corresponding tab by visible index, matching the existing Ctrl+num behavior."

**S2** — Verbatim from PR #5 body: "Adds an Alt+digit arm to action() in
src/tui/input.rs that returns Action::SelectTab(index) (1->0, ..., 9->8,
0->9)."

**S3** — Verbatim from PR #5 body: "Updates the existing
ctrl_numbers_select_tabs_and_alt_arrows_walk_agents test: Alt+3 now expects
SelectTab(2) instead of Ignore."

**S4** — Verbatim from PR #5 body: "Adds alt_numbers_select_tabs test covering
all digits 1-9 and 0."

**S5** — Verbatim from PR #5 body: "Ctrl+num is left unchanged and still works.
The handle_key() flow in src/tui/mod.rs already dispatches SelectTab to
select_tab_index(), which activates the tab and rebuilds the view."

Out of scope: Ctrl+num changes, issue #2 (branch on sidebar row), push and PR
creation (user decisions).

## Tasks

| ID | S# | Route | Commit | Status |
| --- | --- | --- | --- | --- |
| T1 | S1,S2,S5 | parent | pending | Alt+digit arm in action() |
| T2 | S3,S4 | parent | pending | Update existing test + add alt_numbers_select_tabs test |
| T3 | S5 | parent | done — 2b8a37e feat(tui): select tab with alt+num | clippy, docs, commit |

## Log

L1 — User: "Hay algo pendiente no se si es una issue o una pr" then "Vamos a
trabajar en eso, haremos un odd, empezamos por analizar lo que dice, que
plantea que propone y decime que sugeris antes de hacer nada" then "Ambos en el
orden sugerido y de a uno". Parent proposed PR #5 first, issue #2 second, one
at a time, option 2 for issue #2.
L2 — Verified: cargo test --all-targets 271 passed, clippy clean.
L3 — Commit: 2b8a37e feat(tui): select tab with alt+num (main). Not pushed — push/PR merge are user decisions.
