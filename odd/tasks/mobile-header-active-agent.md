# Mobile header: active-agent band

## Header

Replace the mobile band's first two rows — connection mark + tab name + pane state, and the TUI's launch path — with information about the active agent/terminal: state plus repo name on row 1, branch (or app name until the worktree is known) on row 2. The counts row and the toggle block stay.

## Specs

**S1** — Row 1 of the mobile band shows the active agent/terminal state and repo name; the connection mark and the tab name are gone.
- User string, verbatim: `(punto verde) tab • attached`
- User string, verbatim: "la primer y segunda linea no es relevante. Deberia actualizarse con el sgente o terminal sctiva con su infirmacion relevante, por lo menos lo que logramos hacer en el row del agente hadta que logremos obteer el worktree"
- User string, verbatim: "No se bien que es el glyph y el state word, pero si es lo del punto verde y el "tab" prefiero directamente wue no este y reemplazarlo por algo util."
- Current code: `draw_header` row 1 renders `mark` + `app.workspace()` + `app.pane_state()` (view.rs:423-435).

**S2** — Row 2 of the mobile band shows the active agent's branch, falling back to the app name until worktree data is available; the TUI launch path is gone.
- User string, verbatim: `/path/de/donde/se/abrio/la/tui`
- Current code: `draw_header` row 2 renders `fit(&app.path, left_width)` (view.rs:436).

**S3** — Row 3 (agent counts) and the right-hand toggle block are unchanged.
- User string, verbatim: `x iddle • X work • .... etc`
- The user did not flag this row or the toggle; they stay as-is. Desktop has no band (`zones` returns `header: None` when wide).

## Tasks

- T1 · Pin the old band content with tests, then write RED tests for S1-S2 — tests in view.rs.
- T2 · Add a helper resolving the active terminal and its repo/branch; change `draw_header` rows 1-2 (S1-S2).
- T3 · Update existing band-content tests that assert the removed mark/workspace/pane-state/path (S1-S2).
- T4 · Update `design/system.md` if it describes the removed band rows.
- T5 · Run `cargo test --all-targets` and `cargo clippy --all-targets -- -D warnings`.

## Log

L1 — User request, verbatim: "Bien te cuento, en la vista mobile que de momentoes la mas imoortsnte veo en el heder: \n\n(punto verde) tab • attached\n/path/de/donde/se/abrio/la/tui\nx iddle • X work • .... etc\n\n\nla primer y segunda linea no es relevante. Deberia actualizarse con el sgente o terminal sctiva con su infirmacion relevante, por lo menos lo que logramos hacer en el row del agente hadta que logremos obteer el worktree"
L2 — User clarification, verbatim: "No se bien que es el glyph y el state word, pero si es lo del punto verde y el "tab" prefiero directamente wue no este y reemplazarlo por algo util."
L3 — Seal: user wrote "dale, sellafo" after the plan with two decisions resolved (drop mark and tab; row 2 falls back to app name when no branch).
L4 — Commit on feat/agent-row-shrink implements S1-S3 (T1-T5): mobile band row 1 shows the active agent's state + repo, row 2 shows its branch (fallback: app name, then agent name), row 3 counts and toggle unchanged; design/system.md updated; 277 lib + 2 bin tests pass, clippy clean.
