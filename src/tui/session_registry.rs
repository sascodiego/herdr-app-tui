//! Our own session registration: pi reports its session file and pid here on
//! session start, so the TUI can match an agent to its transcript and read the
//! last registered worktree deterministically. All writes come from this
//! binary; pi only gets a generated hook that calls `--register`.

use crate::persist::write_atomic;
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "herdr-tui.session/v1";

/// The session facts a pi hook reports.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionRegistration {
    pub schema: String,
    pub session_id: String,
    pub session_file: String,
    pub pid: u32,
    pub cwd: Option<String>,
    /// Seconds since the Unix epoch; no chrono dependency in the TUI.
    pub updated_at: u64,
}

impl SessionRegistration {
    pub fn new(session_id: String, session_file: String, pid: u32, cwd: Option<String>) -> Self {
        Self {
            schema: SCHEMA.to_string(),
            session_id,
            session_file,
            pid,
            cwd,
            updated_at: now_seconds(),
        }
    }
}

fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn home() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from)
}

/// Where registrations live, overridable for tests and custom installs.
pub fn directory() -> Option<std::path::PathBuf> {
    home().map(|home| home.join(".pi/agent/herdr/sessions"))
}

/// Validate and write one registration, then drop orphaned ones.
pub fn register(
    directory: &std::path::Path,
    registration: &SessionRegistration,
    is_live: fn(u32) -> bool,
) -> Result<std::path::PathBuf, String> {
    if registration.session_id.is_empty() || registration.session_id.contains('/') {
        return Err("invalid session id".into());
    }
    if !std::path::Path::new(&registration.session_file).is_file() {
        return Err(format!("session file not found: {}", registration.session_file));
    }
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let path = directory.join(format!("{}.json", registration.session_id));
    let body = serde_json::to_vec_pretty(registration).map_err(|error| error.to_string())?;
    write_atomic(&path, body).map_err(|error| error.to_string())?;
    sweep(directory, &path, is_live);
    Ok(path)
}

/// Remove files whose publisher died or whose transcript is gone. The active
/// file is kept even if its pid cannot be checked (unknown process listing).
pub fn sweep(directory: &std::path::Path, keep: &std::path::Path, is_live: fn(u32) -> bool) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.filter_map(|entry| entry.ok()) {
        let path = entry.path();
        if path == keep || path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(&path) else { continue };
        let Ok(registration) = serde_json::from_str::<SessionRegistration>(&body) else { continue };
        if registration.schema != SCHEMA {
            continue;
        }
        if !is_live(registration.pid) || !std::path::Path::new(&registration.session_file).is_file() {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Find the registration for a live terminal pid.
pub fn find_by_pid(directory: &std::path::Path, pid: u32, is_live: fn(u32) -> bool) -> Option<SessionRegistration> {
    if !is_live(pid) {
        return None;
    }
    let mut found: Vec<SessionRegistration> = std::fs::read_dir(directory)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .filter_map(|body| serde_json::from_str::<SessionRegistration>(&body).ok())
        .filter(|registration| registration.schema == SCHEMA && registration.pid == pid)
        .collect();
    found.sort_by_key(|registration| registration.updated_at);
    found.pop()
}

/// Read the last `gentle-pi.session-worktree/v1` entry with explicit evidence
/// from a session JSONL, scanning lines in reverse without loading the file.
pub fn last_explicit_worktree(session_file: &std::path::Path) -> Option<String> {
    const ENTRY: &str = "gentle-pi.session-worktree/v1";
    let body = std::fs::read_to_string(session_file).ok()?;
    for line in body.lines().rev() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if value.get("customType").and_then(serde_json::Value::as_str) != Some(ENTRY) {
            continue;
        }
        let data = value.get("data")?;
        if data.get("evidence").and_then(serde_json::Value::as_str) != Some("explicit") {
            continue;
        }
        if let Some(root) = data.get("root").and_then(serde_json::Value::as_str) {
            return Some(root.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("herdr-tui-registry-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn session_file(root: &std::path::Path, name: &str) -> String {
        std::fs::create_dir_all(root).unwrap_or_default();
        let path = root.join(name);
        std::fs::write(&path, "{}").unwrap_or_default();
        path.display().to_string()
    }

    #[test]
    fn registers_and_finds_by_pid() {
        let root = fixture("register");
        let sessions = root.join("sessions");
        let file = session_file(&sessions, "session.jsonl");
        let registration = SessionRegistration::new("abc".into(), file, 4242, None);
        let path = register(&sessions, &registration, |_| true).unwrap();
        assert_eq!(path.file_name().and_then(|name| name.to_str()), Some("abc.json"));
        assert_eq!(find_by_pid(&sessions, 4242, |_| true), Some(registration));
    }

    #[test]
    fn a_missing_session_file_is_rejected() {
        let root = fixture("missing-file");
        let registration = SessionRegistration::new("abc".into(), "/no/such/session.jsonl".into(), 4242, None);
        assert!(register(&root.join("sessions"), &registration, |_| true).is_err());
    }

    #[test]
    fn sweeps_dead_publishers_and_missing_transcripts() {
        let root = fixture("sweep");
        let dir = root.join("sessions");
        std::fs::create_dir_all(&dir).unwrap_or_default();
        let alive_file = session_file(&root, "alive.jsonl");
        let keep = dir.join("active.json");
        let active = SessionRegistration::new("active".into(), alive_file.clone(), 100, None);
        write_atomic(&keep, serde_json::to_vec(&active).unwrap()).unwrap_or_default();
        let dead = SessionRegistration::new("dead".into(), alive_file, 200, None);
        write_atomic(&dir.join("dead.json"), serde_json::to_vec(&dead).unwrap()).unwrap_or_default();
        let gone = SessionRegistration::new("gone".into(), "/no/such/file.jsonl".into(), 300, None);
        write_atomic(&dir.join("gone.json"), serde_json::to_vec(&gone).unwrap()).unwrap_or_default();

        sweep(&dir, &keep, |pid| pid == 100);

        assert!(keep.is_file());
        assert!(!dir.join("dead.json").exists());
        assert!(!dir.join("gone.json").exists());
    }

    #[test]
    fn reads_the_last_explicit_worktree() {
        let root = fixture("last-worktree");
        std::fs::create_dir_all(&root).unwrap_or_default();
        let file = root.join("session.jsonl");
        let lines = [
            serde_json::json!({"type":"custom","customType":"gentle-pi.session-worktree/v1","data":{"sessionId":"s","root":"/repo","evidence":"session:cwd"}}),
            serde_json::json!({"type":"custom","customType":"gentle-pi.session-worktree/v1","data":{"sessionId":"s","root":"/first","evidence":"explicit"}}),
            serde_json::json!({"type":"message","content":"noise"}),
            serde_json::json!({"type":"custom","customType":"gentle-pi.session-worktree/v1","data":{"sessionId":"s","root":"/last","evidence":"explicit"}}),
        ];
        let body = lines.iter().map(|line| line.to_string()).collect::<Vec<_>>().join("\n");
        std::fs::write(&file, body).unwrap_or_default();
        assert_eq!(last_explicit_worktree(&file).as_deref(), Some("/last"));
    }

    #[test]
    fn no_explicit_worktree_returns_none() {
        let root = fixture("no-worktree");
        std::fs::create_dir_all(&root).unwrap_or_default();
        let file = root.join("session.jsonl");
        std::fs::write(&file, "{not json\n").unwrap_or_default();
        assert_eq!(last_explicit_worktree(&file), None);
    }
}
