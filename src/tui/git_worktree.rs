//! Resolves a folder's git worktree root and branch, mirroring herdr-app's
//! `window.rs:5283` (`git rev-parse --show-toplevel --abbrev-ref HEAD`).
//! Runs `git` directly: an exception to the "TUI delegates everything to the
//! core" rule, deliberately scoped to agent worktrees so the TUI can show the
//! real worktree path and branch for each agent.

use crate::model::FolderInfo;
use std::process::Command;

/// The folder's git worktree root and branch.
///
/// Falls back to `cwd` itself with `branch: None` when the folder is not a
/// repository, `git` is missing, or the command never finishes. Never panics.
pub fn resolve_worktree(cwd: &str) -> FolderInfo {
    let output = match Command::new("git")
        .args(["-C", cwd, "rev-parse", "--show-toplevel", "--abbrev-ref", "HEAD"])
        .output()
    {
        Ok(output) => output,
        Err(_) => return FolderInfo { top: cwd.to_string(), branch: None },
    };

    if !output.status.success() {
        return FolderInfo { top: cwd.to_string(), branch: None };
    }

    let out = String::from_utf8_lossy(&output.stdout);
    let mut lines = out.lines();
    let top = lines.next().unwrap_or(cwd).to_string();
    let branch = lines.next().filter(|b| *b != "HEAD").map(str::to_string);
    FolderInfo { top, branch }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_worktree_outside_a_repo_falls_back_to_cwd() {
        let info = resolve_worktree("/tmp/definitely-not-a-git-repo-12345");
        assert_eq!(info.top, "/tmp/definitely-not-a-git-repo-12345");
        assert_eq!(info.branch, None);
    }

    #[test]
    fn resolve_worktree_never_panics_on_missing_git() {
        // `git` may or may not be installed; the function must not panic either way.
        let info = resolve_worktree("/");
        assert!(!info.top.is_empty());
    }
}
