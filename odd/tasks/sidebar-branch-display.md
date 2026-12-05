# Sidebar branch display

Objective: show each workspace item's repo branch on row two of the sidebar
instead of the folder path, resolving git off the render path with a per-folder
cache and a safe fallback. Branch: `main` (issue #2). Delivery strategy:
ask-on-risk (touches render path and spawns a process). Test runner:
`cargo test --all-targets`, `cargo clippy --all-targets -- -D warnings`.

## Specs

**S1** — Verbatim from issue #2 body: "Row two of a workspace item shows the
current branch (feat/daemon, main) instead of the folder path."

**S2** — Verbatim from issue #2 body (Acceptance criteria):
- "A workspace item's second row shows the branch when git reports one."
- "The branch is resolved off the render path and cached per folder."
- "A folder outside a repository, a missing git, or a timeout falls back to
  the folder path; it never panics or blocks a frame."
- "A failed resolution does not repeat every frame; retry is bounded."

**S3** — Verbatim from issue #2 body (Recommendation): "Short term, option 2
behind the same cache herdr-app uses, so behaviour matches the official client.
Long term, option 3, which removes the per-client git call entirely."

Out of scope: herdr-core upstream change (option 3), PR #5 (already merged into
main via 2b8a37e), push and PR creation.

## Tasks

| ID | S# | Route | Commit | Status |
| --- | --- | --- | --- | --- |
| T1 | S1,S2,S3 | parent | pending | Design + implement folder/git resolution off render path, cached per folder |
| T2 | S1,S2 | parent | pending | Wire branch into space_detail (row two) with fallback to folder path |
| T3 | S2 | parent | pending | Tests: branch shown, fallback, no panic, bounded retry |
| T4 | S2,S3 | parent | pending | clippy, docs, commit |

## Log

L1 — User: "Hay algo pendiente no se si es una issue o una pr" then "Vamos a
trabajar en eso, haremos un odd, empezamos por analizar lo que dice, que
plantea que propone y decime que sugeris antes de hacer nada" then "Ambos en el
orden sugerido y de a uno". Parent proposed PR #5 first, issue #2 second, one
at a time, option 2 for issue #2.

L2 — PR #5 completed: 2b8a37e feat(tui): select tab with alt+num (main, not
pushed). cargo test --all-targets 271 passed, clippy clean.

L3 — Starting issue #2 with option 2: git resolution in the TUI, cached per
folder, off the render path, bounded retry, fallback to folder path.
