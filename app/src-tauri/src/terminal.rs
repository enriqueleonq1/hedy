//! Terminal sessions shown with xterm.js. Each session is a PTY whose output is
//! streamed to the UI through a Tauri channel, and kept (bounded) so a page that
//! reloads can attach to it again.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use hedy_core::adapters::PtySession;
use hedy_core::application::{AppResult, Hedy};
use hedy_core::domain::LaunchSpec;
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;

/// What to run in a new terminal.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TerminalRequest {
    /// The official login flow of a subscription account.
    Login { account: String },
    /// The project's CLI with its account (like `hedy run`).
    Run { path: PathBuf },
    /// The user's shell, exporting the project account folder.
    Shell { path: Option<PathBuf> },
    /// Installs the code-map server with its official script, which checks the
    /// download's checksum. `--skip-config`: Hedy registers it per run instead
    /// of letting it edit every agent's config.
    InstallCodeMap,
}

pub const CODE_MAP_INSTALL: &str = "curl -fsSL https://raw.githubusercontent.com/DeusData/codebase-memory-mcp/main/install.sh | bash -s -- --skip-config";

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum TerminalEvent {
    /// Base64, because output chunks can split multi-byte characters.
    Data {
        data: String,
    },
    Exit {
        code: Option<u32>,
    },
}

impl TerminalRequest {
    pub fn spec(&self, hedy: &Hedy) -> AppResult<LaunchSpec> {
        match self {
            Self::Login { account } => hedy.login_spec(account),
            Self::Run { path } => {
                let mut spec = hedy.resolve_run(path, None, vec![])?.spec;
                // An AI's session: `hedy` refuses to approve from inside it.
                spec.env
                    .push((hedy_core::domain::env::AGENT_SESSION.into(), "1".into()));
                Ok(spec)
            }
            Self::Shell { path } => {
                let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
                let dir = path
                    .clone()
                    .or_else(|| std::env::var_os("HOME").map(Into::into))
                    .unwrap_or_else(|| "/".into());
                hedy.shell_spec(&dir, &shell)
            }
            Self::InstallCodeMap => Ok(LaunchSpec::program(
                "bash",
                vec!["-c".into(), CODE_MAP_INSTALL.into()],
            )),
        }
    }
}

/// How much of a session's latest output is kept to replay when the UI
/// re-attaches to it (after the window reloads).
pub const SCROLLBACK_BYTES: usize = 200 * 1024;

/// The latest output of a session, at most `limit` bytes.
struct Scrollback {
    bytes: VecDeque<u8>,
    limit: usize,
    /// Older output was dropped, so the first line may be cut.
    trimmed: bool,
}

impl Scrollback {
    fn new(limit: usize) -> Self {
        Self {
            bytes: VecDeque::new(),
            limit,
            trimmed: false,
        }
    }

    fn push(&mut self, data: &[u8]) {
        let data = if data.len() > self.limit {
            self.bytes.clear();
            self.trimmed = true;
            &data[data.len() - self.limit..]
        } else {
            data
        };
        let over = (self.bytes.len() + data.len()).saturating_sub(self.limit);
        if over > 0 {
            self.bytes.drain(..over);
            self.trimmed = true;
        }
        self.bytes.extend(data);
    }

    /// What to replay: from the first whole line once older output was dropped
    /// (a cut escape sequence would garble the screen).
    fn snapshot(&self) -> Vec<u8> {
        let mut all: Vec<u8> = self.bytes.iter().copied().collect();
        if self.trimmed
            && let Some(newline) = all.iter().position(|&b| b == b'\n')
        {
            all.drain(..=newline);
        }
        all
    }
}

/// Where a session's output goes: the channel of the page that opened (or
/// re-attached to) it.
struct Subscriber {
    webview: String,
    events: Channel<TerminalEvent>,
}

struct Output {
    scrollback: Scrollback,
    subscriber: Option<Subscriber>,
    /// The process ended (with this code), for a page that attaches just then.
    ended: Option<Option<u32>>,
}

struct Session {
    pty: Mutex<PtySession>,
    output: Mutex<Output>,
    /// What the UI needs to show it again after a reload (its tab), opaque
    /// here. `None`: a terminal embedded in a view, which ends with its page.
    meta: Option<String>,
}

impl Session {
    /// Keeps the output and hands it to the page, if one is attached. A page
    /// that went away just stops receiving it; the process keeps running.
    fn publish(&self, data: &[u8]) {
        let mut output = self.output.lock().unwrap();
        output.scrollback.push(data);
        let gone = output.subscriber.as_ref().is_some_and(|s| {
            s.events
                .send(TerminalEvent::Data {
                    data: BASE64.encode(data),
                })
                .is_err()
        });
        if gone {
            output.subscriber = None;
        }
    }
}

/// A session the UI can re-attach to.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TerminalSessionInfo {
    pub id: u32,
    pub meta: String,
}

/// Open terminals. The map's lock is only held to look a session up, so a
/// terminal that blocks (a full PTY buffer) never stalls the others.
///
/// Sessions outlive the page: when the window reloads they are detached (their
/// output kept in a bounded scrollback) and the new page re-attaches to them.
/// They do not outlive the app, since the processes are its children.
#[derive(Default)]
pub struct Terminals {
    next_id: AtomicU32,
    sessions: Arc<Mutex<HashMap<u32, Arc<Session>>>>,
}

impl Terminals {
    pub fn open(
        &self,
        spec: &LaunchSpec,
        size: (u16, u16),
        meta: Option<String>,
        webview: String,
        events: Channel<TerminalEvent>,
    ) -> Result<u32, String> {
        let (pty, mut reader) =
            PtySession::spawn(spec, size.0, size.1).map_err(|e| e.to_string())?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let session = Arc::new(Session {
            pty: Mutex::new(pty),
            output: Mutex::new(Output {
                scrollback: Scrollback::new(SCROLLBACK_BYTES),
                subscriber: Some(Subscriber { webview, events }),
                ended: None,
            }),
            meta,
        });
        self.sessions
            .lock()
            .unwrap()
            .insert(id, Arc::clone(&session));

        let sessions = Arc::clone(&self.sessions);
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => session.publish(&buf[..n]),
                }
            }
            // The process ended (or was closed): forget it, then report how.
            sessions.lock().unwrap().remove(&id);
            let code = session
                .pty
                .lock()
                .unwrap()
                .wait_exit(std::time::Duration::from_millis(500));
            let mut output = session.output.lock().unwrap();
            output.ended = Some(code);
            if let Some(subscriber) = output.subscriber.take() {
                let _ = subscriber.events.send(TerminalEvent::Exit { code });
            }
        });
        Ok(id)
    }

    fn get(&self, id: u32) -> Result<Arc<Session>, String> {
        self.sessions
            .lock()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("la terminal {id} ya no existe"))
    }

    fn with<T>(
        &self,
        id: u32,
        f: impl FnOnce(&mut PtySession) -> Result<T, String>,
    ) -> Result<T, String> {
        let session = self.get(id)?;
        let mut pty = session.pty.lock().unwrap();
        f(&mut pty)
    }

    pub fn write(&self, id: u32, data: &str) -> Result<(), String> {
        self.with(id, |s| s.write(data.as_bytes()).map_err(|e| e.to_string()))
    }

    pub fn resize(&self, id: u32, cols: u16, rows: u16) -> Result<(), String> {
        self.with(id, |s| s.resize(cols, rows).map_err(|e| e.to_string()))
    }

    /// The sessions a page can show again as tabs, oldest first.
    pub fn sessions(&self) -> Vec<TerminalSessionInfo> {
        let mut list: Vec<TerminalSessionInfo> = self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .filter_map(|(&id, s)| s.meta.clone().map(|meta| TerminalSessionInfo { id, meta }))
            .collect();
        list.sort_by_key(|s| s.id);
        list
    }

    /// Sends a session's output to a (new) page: first the scrollback, then
    /// what comes next. It replaces the page it went to before.
    pub fn attach(
        &self,
        id: u32,
        webview: String,
        events: Channel<TerminalEvent>,
    ) -> Result<(), String> {
        let session = self.get(id)?;
        let mut output = session.output.lock().unwrap();
        let replay = output.scrollback.snapshot();
        if !replay.is_empty() {
            events
                .send(TerminalEvent::Data {
                    data: BASE64.encode(replay),
                })
                .map_err(|e| e.to_string())?;
        }
        if let Some(code) = output.ended {
            let _ = events.send(TerminalEvent::Exit { code });
        } else {
            output.subscriber = Some(Subscriber { webview, events });
        }
        Ok(())
    }

    /// The page `webview` is (re)loading: its tabs' sessions keep running,
    /// detached until it attaches again; terminals embedded in its views end.
    pub fn detach_webview(&self, webview: &str) {
        let all: Vec<(u32, Arc<Session>)> = self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .map(|(&id, s)| (id, Arc::clone(s)))
            .collect();
        for (id, session) in all {
            let mut output = session.output.lock().unwrap();
            if !output
                .subscriber
                .as_ref()
                .is_some_and(|s| s.webview == webview)
            {
                continue;
            }
            output.subscriber = None;
            drop(output);
            if session.meta.is_none() {
                self.close(id);
            }
        }
    }

    /// Ends the process (if still running) and forgets the session. The
    /// reader thread then sees the end of the output and reports the exit.
    pub fn close(&self, id: u32) {
        let session = self.sessions.lock().unwrap().remove(&id);
        if let Some(session) = session {
            session.pty.lock().unwrap().kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_from_ui_json() {
        let req: TerminalRequest =
            serde_json::from_str(r#"{"kind":"login","account":"claude-personal"}"#).unwrap();
        assert!(matches!(req, TerminalRequest::Login { account } if account == "claude-personal"));
        let req: TerminalRequest = serde_json::from_str(r#"{"kind":"shell","path":null}"#).unwrap();
        assert!(matches!(req, TerminalRequest::Shell { path: None }));
        let req: TerminalRequest = serde_json::from_str(r#"{"kind":"installCodeMap"}"#).unwrap();
        assert!(matches!(req, TerminalRequest::InstallCodeMap));
    }

    #[test]
    fn scrollback_keeps_only_the_latest_bytes() {
        let mut buffer = Scrollback::new(10);
        buffer.push(b"abc");
        buffer.push(b"def");
        assert_eq!(buffer.snapshot(), b"abcdef");
        assert!(!buffer.trimmed);

        buffer.push(b"ghijkl");
        assert_eq!(buffer.bytes.len(), 10);
        assert!(buffer.trimmed);

        // A chunk larger than the limit keeps its own end.
        buffer.push(b"0123456789ABCDEF");
        assert_eq!(buffer.bytes.len(), 10);
        assert_eq!(
            buffer.bytes.iter().copied().collect::<Vec<_>>(),
            b"6789ABCDEF"
        );
    }

    #[test]
    fn a_trimmed_scrollback_replays_from_a_whole_line() {
        let mut buffer = Scrollback::new(12);
        buffer.push(b"first line\nsecond\n");
        // "first line" lost its start: the replay begins at "second".
        assert_eq!(buffer.snapshot(), b"second\n");
        // Without a line break, everything kept is replayed.
        let mut buffer = Scrollback::new(4);
        buffer.push(b"abcdefgh");
        assert_eq!(buffer.snapshot(), b"efgh");
    }

    #[test]
    fn the_default_limit_bounds_long_output() {
        let mut buffer = Scrollback::new(SCROLLBACK_BYTES);
        let mut line = vec![b'x'; 1023];
        line.push(b'\n');
        for _ in 0..400 {
            buffer.push(&line);
        }
        assert_eq!(buffer.bytes.len(), SCROLLBACK_BYTES);
        assert!(buffer.snapshot().len() <= SCROLLBACK_BYTES);
    }

    /// A channel that records what it receives, as the page would.
    fn recording() -> (Channel<TerminalEvent>, Arc<Mutex<Vec<String>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        let channel = Channel::new(move |body| {
            if let tauri::ipc::InvokeResponseBody::Json(json) = body {
                sink.lock().unwrap().push(json);
            }
            Ok(())
        });
        (channel, seen)
    }

    fn output_of(seen: &Arc<Mutex<Vec<String>>>) -> String {
        let mut text = String::new();
        for json in seen.lock().unwrap().iter() {
            let event: serde_json::Value = serde_json::from_str(json).unwrap();
            if let Some(data) = event["data"].as_str() {
                text.push_str(&String::from_utf8_lossy(&BASE64.decode(data).unwrap()));
            }
        }
        text
    }

    fn wait_for(what: impl Fn() -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !what() {
            assert!(std::time::Instant::now() < deadline, "timed out");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    #[test]
    fn a_reloaded_page_attaches_again_and_gets_the_scrollback() {
        let terminals = Terminals::default();
        let spec = LaunchSpec::program("sh", vec!["-c".into(), "printf hello; sleep 30".into()]);
        let (first, first_seen) = recording();
        let tab = terminals
            .open(
                &spec,
                (80, 24),
                Some("{\"title\":\"t\"}".into()),
                "main".into(),
                first,
            )
            .unwrap();
        let (embedded, _) = recording();
        let view = terminals
            .open(&spec, (80, 24), None, "main".into(), embedded)
            .unwrap();
        wait_for(|| output_of(&first_seen).contains("hello"));
        assert_eq!(
            terminals.sessions(),
            vec![TerminalSessionInfo {
                id: tab,
                meta: "{\"title\":\"t\"}".into()
            }]
        );

        // The page reloads: its tab's process keeps running, the embedded one ends.
        terminals.detach_webview("main");
        assert!(terminals.get(tab).is_ok());
        assert!(terminals.get(view).is_err());

        let (second, second_seen) = recording();
        terminals.attach(tab, "main".into(), second).unwrap();
        assert!(output_of(&second_seen).contains("hello"));

        // Closing the tab still ends it, and the page hears how.
        terminals.close(tab);
        wait_for(|| {
            second_seen
                .lock()
                .unwrap()
                .iter()
                .any(|e| e.contains("\"exit\""))
        });
        assert!(terminals.sessions().is_empty());
        assert!(terminals.attach(tab, "main".into(), recording().0).is_err());
    }

    #[test]
    fn events_are_tagged() {
        let json = serde_json::to_value(TerminalEvent::Exit { code: Some(0) }).unwrap();
        assert_eq!(json["event"], "exit");
        assert_eq!(json["code"], 0);
    }
}
