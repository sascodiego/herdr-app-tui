//! Reads Gentle Shell desktop snapshots and matches them to herdr-core
//! terminals. The source is `<agentDir>/desktop/sessions/<sessionId>.json`
//! (schema `gentle-shell.desktop-feed/v1`), never the session transcript.
//!
//! A snapshot is matched to a terminal by the publisher's process id: the
//! snapshot's `identity.pid` and the core terminal's `foreground.pid`. When a
//! session publishes nothing usable, the caller falls back to git.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// Normalized facts one agent session publishes about its checkout.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentSession {
    pub session_id: String,
    pub session_file: Option<String>,
    /// The worktree root the session reports, when it reports one.
    pub worktree: Option<String>,
    pub branch: Option<String>,
    /// The folder the process actually works in.
    pub cwd: Option<String>,
}

/// A replaceable source of session facts. Our own registry is first; the
/// desktop feed is a fallback; another agent kind adds an arm, no consumer change.
pub trait SessionSource {
    fn find(&self, pid: u32) -> Option<AgentSession>;
}

/// Reads the registrations written by `herdr-app-tui --register`.
pub struct SessionRegistrySource {
    directory: PathBuf,
    alive: fn(u32) -> bool,
}

impl SessionRegistrySource {
    pub fn new(directory: PathBuf, alive: fn(u32) -> bool) -> Self {
        Self { directory, alive }
    }
}

impl SessionSource for SessionRegistrySource {
    fn find(&self, pid: u32) -> Option<AgentSession> {
        let registration = super::session_registry::find_by_pid(&self.directory, pid, self.alive)?;
        Some(AgentSession {
            session_id: registration.session_id,
            session_file: Some(registration.session_file),
            worktree: None, // filled from the JSONL by the consumer
            branch: None,
            cwd: registration.cwd,
        })
    }
}

/// The desktop-feed source. Reads the private `desktop/sessions` folder of
/// every known agent dir. The TUI process, not the agent, owns these reads.
pub struct DesktopFeed {
    agent_dirs: Vec<PathBuf>,
    alive: fn(u32) -> bool,
}

const FEED_SCHEMA: &str = "gentle-shell.desktop-feed/v1";
const MAX_AGENT_DIRS: usize = 8;

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Expand `~` and keep only absolute paths, as the desktop reader does.
fn expand_root(value: &str, home: &Path) -> Option<PathBuf> {
    let tail = value.strip_prefix("~/")?;
    Some(home.join(tail))
}

/// Bundled and Pi agent dirs first, then the configured extras.
fn default_agent_dirs() -> Vec<PathBuf> {
    let Some(home) = home() else { return Vec::new() };
    let mut roots = vec![home.join(".gentle-shell/agent"), home.join(".pi/agent")];

    let config = home.join(".config/herdr-app/gentle-shell-roots.json");
    let Ok(text) = std::fs::read_to_string(config) else { return roots };
    let Ok(value) = serde_json::from_str::<Value>(&text) else { return roots };
    {
        let empty: &[Value] = &[];
        let entries: &[Value] = value
            .get("roots")
            .and_then(Value::as_array)
            .or_else(|| value.as_array())
            .map_or(empty, Vec::as_slice);
        for entry in entries.iter().filter_map(Value::as_str) {
            if roots.len() >= MAX_AGENT_DIRS {
                break;
            }
            if let Some(root) = expand_root(entry, &home)
                && !roots.contains(&root)
            {
                roots.push(root);
            }
        }
    }
    roots
}

/// A snapshot counts only while its publisher still runs. On Linux the proc
/// entry answers without spawning a process; elsewhere one listing per lookup.
fn publisher_alive(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new("/proc").join(pid.to_string()).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let pid = pid.to_string();
        let output = std::process::Command::new("ps").arg("-p").arg(&pid).output();
        output.is_ok_and(|result| result.status.success())
    }
}

impl DesktopFeed {
    pub fn new() -> Self {
        Self { agent_dirs: default_agent_dirs(), alive: publisher_alive }
    }

    /// Private agent dirs are denied to the agent's own tools; the TUI process
    /// reads them. Exposed so an install with a custom home can supply its own.
    pub fn with_dirs(agent_dirs: Vec<PathBuf>, alive: fn(u32) -> bool) -> Self {
        Self { agent_dirs, alive }
    }
}

/// The source for one detected agent kind. Pi (and gentle-shell, which reports
/// as pi) publishes a desktop feed; an agent we don't know yet publishes
/// nothing here, so the caller keeps its git fallback. Adding a kind is one arm.
pub fn source_for(app: Option<&str>) -> Option<Box<dyn SessionSource>> {
    match app {
        Some("pi") | Some("gentle-shell") => {
            if let Some(directory) = super::session_registry::directory() {
                return Some(Box::new(SessionRegistrySource::new(directory, publisher_alive)));
            }
            Some(Box::new(DesktopFeed::new()))
        }
        _ => None,
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn normalize(value: &Value) -> Option<AgentSession> {
    let identity = value.get("identity")?;
    let session_id = text(identity, "sessionId")?;
    let worktree = value
        .get("changes")
        .and_then(|changes| changes.get("worktrees"))
        .and_then(Value::as_array)
        .and_then(|entries| entries.first())
        .and_then(|entry| {
            text(entry, "path")
                .or_else(|| text(entry, "root"))
                .or_else(|| entry.as_str().map(str::to_string))
        })
        .or_else(|| {
            value
                .get("project")
                .and_then(|project| text(project, "cwd"))
        });
    Some(AgentSession {
        session_id,
        session_file: text(identity, "sessionFile"),
        worktree,
        branch: value.get("project").and_then(|project| text(project, "branch")),
        cwd: text(identity, "realCwd").or_else(|| text(identity, "cwd")),
    })
}

impl Default for DesktopFeed {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionSource for DesktopFeed {
    fn find(&self, pid: u32) -> Option<AgentSession> {
        if !(self.alive)(pid) {
            return None;
        }
        for root in &self.agent_dirs {
            let folder = root.join("desktop/sessions");
            let Ok(entries) = std::fs::read_dir(folder) else { continue };
            let mut files: Vec<PathBuf> = entries.filter_map(|entry| entry.ok()).map(|entry| entry.path()).collect();
            files.sort();
            for file in files {
                if file.extension().and_then(|extension| extension.to_str()) != Some("json") {
                    continue;
                }
                let Ok(body) = std::fs::read_to_string(&file) else { continue };
                let Ok(value) = serde_json::from_str::<Value>(&body) else { continue };
                if value.get("schema").and_then(Value::as_str) != Some(FEED_SCHEMA) {
                    continue;
                }
                let publisher = value
                    .get("identity")
                    .and_then(|identity| identity.get("pid"))
                    .and_then(Value::as_u64);
                if publisher != Some(u64::from(pid)) {
                    continue;
                }
                if let Some(session) = normalize(&value) {
                    return Some(session);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("herdr-tui-feed-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("desktop/sessions")).unwrap_or_default();
        root
    }

    fn snapshot(root: &Path, file: &str, body: &str) {
        let _ = fs::write(root.join("desktop/sessions").join(file), body);
    }

    fn feed(root: &Path, alive: fn(u32) -> bool) -> DesktopFeed {
        DesktopFeed::with_dirs(vec![root.to_path_buf()], alive)
    }

    const VALID: &str = r#"{
      "schema":"gentle-shell.desktop-feed/v1",
      "identity":{"sessionId":"abc-123","sessionFile":"/home/u/.pi/agent/sessions/x.jsonl","cwd":"/repo","realCwd":"/worktrees/feat","pid":4242,"agentDir":"/home/u/.pi/agent"},
      "project":{"cwd":"/worktrees/feat","branch":"feat/x"},
      "changes":{"worktrees":[{"path":"/worktrees/feat","branch":"feat/x"}]}
    }"#;

    #[test]
    fn matches_a_live_snapshot_by_pid() {
        let root = fixture("live");
        snapshot(&root, "abc-123.json", VALID);
        let found = feed(&root, |_| true).find(4242);
        assert_eq!(
            found,
            Some(AgentSession {
                session_id: "abc-123".into(),
                session_file: Some("/home/u/.pi/agent/sessions/x.jsonl".into()),
                worktree: Some("/worktrees/feat".into()),
                branch: Some("feat/x".into()),
                cwd: Some("/worktrees/feat".into()),
            })
        );
    }

    #[test]
    fn a_dead_publisher_publishes_nothing() {
        let root = fixture("dead");
        snapshot(&root, "abc-123.json", VALID);
        assert_eq!(feed(&root, |_| false).find(4242), None);
    }

    #[test]
    fn corrupt_json_is_ignored() {
        let root = fixture("corrupt");
        snapshot(&root, "abc-123.json", "{not json");
        assert_eq!(feed(&root, |_| true).find(4242), None);
    }

    #[test]
    fn missing_folder_is_not_an_error() {
        let root = fixture("missing");
        let _ = fs::remove_dir_all(root.join("desktop"));
        assert_eq!(feed(&root, |_| true).find(4242), None);
    }

    #[test]
    fn another_pids_snapshot_is_not_used() {
        let root = fixture("other-pid");
        snapshot(&root, "abc-123.json", VALID);
        assert_eq!(feed(&root, |_| true).find(9999), None);
    }

    #[test]
    fn unknown_schema_is_ignored() {
        let root = fixture("schema");
        snapshot(&root, "abc-123.json", &VALID.replace("gentle-shell.desktop-feed/v1", "other/v9"));
        assert_eq!(feed(&root, |_| true).find(4242), None);
    }
}

