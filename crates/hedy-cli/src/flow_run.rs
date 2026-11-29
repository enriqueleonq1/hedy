//! `hedy flow run <flow> "<request>"`: a flow started and followed in the
//! terminal (docs/decisions.md §44). Each role's start, each check and the
//! end are printed; approvals, plans and permission requests are asked here,
//! one at a time.
//!
//! `hedy do "<request>"` follows a task with one AI the same way, with the
//! project's way of working (docs/decisions.md §60): its plan is approved with
//! Enter or corrected by writing, and Hedy's checks are printed.
//!
//! In a terminal (stdin and stdout, no `--json`) keys are read one by one
//! (`keys`): a line under the output takes a message for the agent while it
//! works (queued for the end of its turn, as the app's «En cola»), Shift+Tab
//! cycles this task's permission mode, Ctrl+G writes in the editor, and a
//! permission request shows what it would create, edit or run with `[s] sí
//! · [N] no · [t] todo en esta tarea` (Enter is the capital one).
//!
//! Questions are asked in the terminal even when the output goes elsewhere
//! (`hedy do … | tee log`), through `/dev/tty`. With no terminal at all
//! nothing is answered for the user: a plan or an approval waits for the app,
//! a permission request stops the task, and the exit code says so. A closed
//! input (Ctrl+D, a closed terminal) stops the task like Ctrl+C.
//!
//! With `--json` stdout carries only NDJSON, one object per line: `started`,
//! each of the task's events as Hedy stores them (tagged by `kind`, plus
//! `task`), and `ended`. Questions still go to the terminal (`/dev/tty`) and
//! notices to stderr. With `--yes` the plan, the permission requests and a
//! flow's approvals are answered yes; what Hedy denies by itself (blocked
//! files, outside the copy, a protected project) stays denied.

use std::collections::VecDeque;
use std::fmt::Display;
use std::fs::File;
use std::io::{BufRead, BufReader, IsTerminal, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, Once, mpsc};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use hedy_core::application::ports::TaskEvents;
use hedy_core::application::{Hedy, NewTask, TaskReport};
use hedy_core::domain::{
    AgentEvent, Decision, Ending, ModelFit, PermissionMode, Task, TaskId, TaskMode, TaskStatus,
    WorkingStyle,
};
use hedy_core::tr;

use crate::commands::{
    ending_key, permission_mode_text, project_here, refuse_in_agent_session, tokens, usd,
};
use crate::keys::{self, Asking, Edit, InputLine, Key, KeyMode, Pick, Typed};
use crate::permission::{self, Action, Line};
use crate::style::Style;
use crate::task::{self as task_cmd, AcceptEnd};
use crate::team::clean;

/// How often the wait looks at the task, in case it ended elsewhere.
const POLL: Duration = Duration::from_secs(1);
/// How often the spinner moves.
const TICK: Duration = Duration::from_millis(100);
/// Quiet this long before the spinner shows, so quick steps do not flicker.
const QUIET: Duration = Duration::from_millis(400);
/// Longest text of a role's work shown before an approval.
const SHOWN: usize = 2_000;
/// Lines of an agent's message shown while it works.
const MESSAGE_LINES: usize = 6;
/// Lines of the agent's last words shown at the end.
const SUMMARY_LINES: usize = 24;
/// Reads in a row shown before the rest are only counted.
const READS_SHOWN: usize = 3;
/// How long each look at the keyboard (and then at the task) waits, with
/// single keys.
const KEY_WAIT: Duration = Duration::from_millis(50);

/// How a followed task ended, which is the command's exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Ready for review, or finished: 0.
    Done,
    /// Failed, or stopped on an error: 1.
    Failed,
    /// Waits for the user (a plan, a permission, an approval), or a
    /// permission could not be asked for lack of a terminal: 2.
    Waiting,
    /// Stopped by the user (Ctrl+C, Ctrl+D, a closed terminal): 130.
    Stopped,
}

impl Outcome {
    pub fn number(self) -> u8 {
        match self {
            Self::Done => 0,
            Self::Failed => 1,
            Self::Waiting => 2,
            Self::Stopped => 130,
        }
    }

    pub fn code(self) -> ExitCode {
        ExitCode::from(self.number())
    }
}

/// How a followed task is shown and answered (`--json`, `--yes`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Follow {
    /// NDJSON on stdout; notices on stderr, questions on the terminal.
    pub json: bool,
    /// Yes to the plan, to each permission request and to a flow's approvals.
    pub yes: bool,
}

/// What `hedy do` changes of the project's way of working, for this task only.
#[derive(Debug, Clone, Default)]
pub struct TaskOptions {
    pub plan: Option<bool>,
    pub model: Option<String>,
    pub account: Option<String>,
    pub permissions: Option<PermissionMode>,
}

/// How [`follow`] works: with one AI (whose plan Enter approves), and as asked.
#[derive(Debug, Clone, Copy)]
struct How {
    one_ai: bool,
    follow: Follow,
}

/// One NDJSON line on stdout. A closed pipe is not an error: the task goes on.
fn emit(value: &serde_json::Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{value}");
    let _ = out.flush();
}

/// A task's event as an NDJSON object: its stored shape plus `task`.
fn event_line(id: &TaskId, event: &AgentEvent) -> serde_json::Value {
    let mut value = serde_json::to_value(event).unwrap_or_default();
    if let Some(object) = value.as_object_mut() {
        object.insert("task".into(), id.as_str().into());
    }
    value
}

/// The first line of `--json`: the task, and who works on it.
fn emit_started(hedy: &Hedy, task: &Task) {
    emit(&serde_json::json!({
        "kind": "started",
        "task": task.id.as_str(),
        "short": hedy.short_task_id(&task.id),
        "title": task.title,
        "account": task.account.as_str(),
        "model": task.model,
    }));
}

/// The last line of `--json`: how it ended, its exit code and what it cost.
fn emit_ended(hedy: &Hedy, id: &TaskId, outcome: Outcome) {
    let task = hedy.task(id).ok();
    let report = hedy.task_report(id).ok();
    emit(&serde_json::json!({
        "kind": "ended",
        "task": id.as_str(),
        "short": hedy.short_task_id(id),
        "status": task.map(|t| t.status),
        "ending": report.as_ref().and_then(|r| r.ending).map(ending_key),
        "exitCode": outcome.number(),
        "files": report.as_ref().and_then(|r| r.files_changed),
        "tokens": report.as_ref().map(|r| r.usage.total_tokens()),
        "costUsd": report.as_ref().and_then(|r| r.usage.cost_usd),
    }));
}

/// The request: as given, from stdin (`-`, or none with a pipe), or written
/// in the editor (none, in a terminal), where lines starting with `#` are
/// left out. An empty one runs nothing.
pub fn read_request(given: Option<&str>) -> Result<String> {
    let stdin = std::io::stdin();
    let text = match given {
        Some(text) if text != "-" => text.to_owned(),
        Some(_) => read_all(stdin)?,
        None if !stdin.is_terminal() => read_all(stdin)?,
        None => {
            let hint = tr!(
                "\n# Escribe qué tiene que hacer la IA. Las líneas que empiezan con # no se envían.\n# Guarda y cierra el editor para empezar; vacío, no se hace nada.\n",
                "\n# Write what the AI has to do. Lines starting with # are not sent.\n# Save and close the editor to start; left empty, nothing is done.\n"
            );
            strip_comments(&crate::editor::edit(&hint, "md")?)
        }
    };
    let text = text.trim();
    if text.is_empty() {
        bail!(
            "{}",
            tr!(
                "la petición está vacía: no se ejecutó nada",
                "the request is empty: nothing was run"
            )
        );
    }
    Ok(text.to_owned())
}

fn read_all(stdin: std::io::Stdin) -> Result<String> {
    let mut text = String::new();
    stdin.lock().read_to_string(&mut text)?;
    Ok(text)
}

/// Stops a model that is clearly not for the account the task uses, and
/// warns about one Hedy does not know (an API's newer model may be fine).
fn check_model(hedy: &Hedy, project: &Path, account: Option<&str>, model: &str) -> Result<()> {
    let (account, fit) = hedy.task_model_fit(project, account, model)?;
    let shown = clean(model);
    let name = clean(&account.name);
    let cli = account.provider.cli_name();
    let s = Style::for_stderr();
    match fit {
        ModelFit::Known => {}
        ModelFit::Unknown { suggestions } => {
            let list = suggestions.join(", ");
            let tail = if list.is_empty() {
                String::new()
            } else {
                tr!(" (conocidos: {list})", " (known ones: {list})")
            };
            eprintln!(
                "{} {}",
                s.warn("!"),
                tr!(
                    "Hedy no conoce el modelo «{shown}» en {name}: lo uso igual{tail}.",
                    "Hedy does not know the model «{shown}» on {name}: using it anyway{tail}."
                )
            );
        }
        ModelFit::Wrong { suggestions } if suggestions.is_empty() => bail!(
            "{}",
            tr!(
                "«{shown}» es un modelo de otro proveedor: {name} usa {cli}, que no lo tiene",
                "«{shown}» is another provider's model: {name} uses {cli}, which does not have it"
            )
        ),
        ModelFit::Wrong { suggestions } => {
            let list = suggestions.join(", ");
            bail!(
                "{}",
                tr!(
                    "{cli} no conoce el modelo «{shown}»: usa {list}, o un id completo (claude-…)",
                    "{cli} does not know the model «{shown}»: use {list}, or a full id (claude-…)"
                )
            )
        }
        ModelFit::Ignored => eprintln!(
            "{} {}",
            s.warn("!"),
            tr!(
                "{cli} elige su propio modelo: -m no cambia nada en {name}.",
                "{cli} picks its own model: -m changes nothing on {name}."
            )
        ),
    }
    Ok(())
}

/// What `--permissions` sets for one task, in the words of `hedy permissions`.
fn permissions_word(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Manual => "manual",
        PermissionMode::AcceptEdits => "edits",
        PermissionMode::Auto => "auto",
    }
}

pub(crate) enum Signal {
    Event(TaskId, AgentEvent),
    Updated(TaskId, TaskStatus),
    /// A line typed by the user (`None`: the input closed).
    Line(Option<String>),
    Interrupt,
}

struct Forward(mpsc::Sender<Signal>);

impl TaskEvents for Forward {
    fn event(&self, id: &TaskId, event: &AgentEvent) {
        let _ = self.0.send(Signal::Event(id.clone(), event.clone()));
    }

    fn task_updated(&self, task: &Task) {
        let _ = self.0.send(Signal::Updated(task.id.clone(), task.status));
    }
}

/// What the user is being asked.
enum Question {
    Permission(String),
    Plan(String),
    Approval,
}

/// Where questions are asked and answered: the terminal itself, or the
/// controlling terminal (`/dev/tty`) when stdin or stdout go elsewhere.
pub(crate) struct Terminal {
    /// Taken by the thread that reads the answers, once the first is asked.
    input: Option<Box<dyn BufRead + Send>>,
    /// Where questions are written when stdout is not the terminal.
    tty: Option<File>,
    /// Single keys (a terminal on both sides, no `--json`): answers and the
    /// line to the agent are read here, never on another thread.
    keys: Option<KeyMode>,
}

impl Terminal {
    /// Where to ask the user something after the task, only when someone is
    /// typing: a script (`< /dev/null`, a test) is never kept waiting.
    pub(crate) fn interactive() -> Option<Self> {
        if std::io::stdin().is_terminal() {
            Self::open_with(false, false)
        } else {
            None
        }
    }

    /// Where a followed task asks: with single keys when it can.
    fn open(json: bool) -> Option<Self> {
        Self::open_with(json, true)
    }

    /// `None`: there is no terminal to ask (CI, a service, `setsid`).
    /// With `json`, questions never go to stdout, which carries only NDJSON.
    fn open_with(json: bool, keys: bool) -> Option<Self> {
        let (stdin_tty, stdout_tty) = (
            std::io::stdin().is_terminal(),
            std::io::stdout().is_terminal(),
        );
        if stdin_tty && stdout_tty && !json {
            return Some(Self {
                input: Some(Box::new(BufReader::new(std::io::stdin()))),
                tty: None,
                keys: if keys { KeyMode::enter() } else { None },
            });
        }
        let tty = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .ok()?;
        let input: Box<dyn BufRead + Send> = if stdin_tty {
            Box::new(BufReader::new(std::io::stdin()))
        } else {
            Box::new(BufReader::new(tty.try_clone().ok()?))
        };
        Some(Self {
            input: Some(input),
            tty: (!stdout_tty || json).then_some(tty),
            keys: None,
        })
    }

    /// Whether answers are single keys read on this thread.
    fn keyed(&self) -> bool {
        self.keys.is_some()
    }

    /// The terminal as it was while the guard lives (a pager, an editor).
    pub(crate) fn pause(&self) -> Option<keys::Pause> {
        self.keys.as_ref().map(KeyMode::pause)
    }

    /// Writes a question, without a line break: the answer follows it.
    fn show(&mut self, question: &str) {
        let mut stdout = std::io::stdout();
        let _ = stdout.flush();
        match &mut self.tty {
            Some(tty) => {
                let _ = write!(tty, "{question} ");
                let _ = tty.flush();
            }
            None => {
                let _ = write!(stdout, "{question} ");
                let _ = stdout.flush();
            }
        }
    }

    /// A question answered before the task starts.
    fn read_line(&mut self, question: &str) -> Result<String> {
        if self.keyed() {
            return match key_line(question, false) {
                Some(line) => Ok(line.trim().to_owned()),
                None => bail!("{}", tr!("no se ejecutó nada", "nothing was run")),
            };
        }
        self.show(question);
        let mut line = String::new();
        let input = self.input.as_mut().context("stdin")?;
        if input.read_line(&mut line)? == 0 {
            bail!("{}", tr!("no se ejecutó nada", "nothing was run"));
        }
        Ok(line.trim().to_owned())
    }

    /// Answers come on their own thread from here on, so Ctrl+C works
    /// mid-question. Only once something is asked: nothing reads the terminal
    /// of a task that asks nothing.
    fn listen(&mut self, tx: &mpsc::Sender<Signal>) {
        if self.keyed() {
            return;
        }
        let Some(mut input) = self.input.take() else {
            return;
        };
        let tx = tx.clone();
        std::thread::spawn(move || {
            loop {
                let mut line = String::new();
                let read = input.read_line(&mut line);
                let signal = match read {
                    Ok(n) if n > 0 => {
                        Signal::Line(Some(line.trim_end_matches(['\n', '\r']).into()))
                    }
                    // End of input or a broken terminal: never an answer.
                    _ => Signal::Line(None),
                };
                let closed = matches!(signal, Signal::Line(None));
                if tx.send(signal).is_err() || closed {
                    return;
                }
            }
        });
    }
}

/// Columns `text` takes on the screen: its characters without the color
/// sequences.
fn visible_len(text: &str) -> usize {
    let mut count = 0;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            count += 1;
        }
    }
    count
}

/// Moves the cursor to `column` of the line it is on.
fn to_column(column: usize) -> String {
    if column == 0 {
        "\r".to_owned()
    } else {
        format!("\r\x1b[{column}C")
    }
}

/// What was written in the editor, without the lines starting with `#`.
fn strip_comments(text: &str) -> String {
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// Opens the editor with `hint` (lines that are not sent) and returns what
/// was written, `None` when it was left empty or could not open.
fn write_in_editor(hint: &str) -> Result<Option<String>> {
    let before = OnInterrupt::Ignore.set();
    let written = crate::editor::edit(hint, "md");
    before.set();
    Ok(Some(strip_comments(&written?)).filter(|text| !text.is_empty()))
}

/// A line written after `question` with single keys (`None`: Ctrl+D on an
/// empty line, or the terminal is gone). With `editor`, Ctrl+G writes it in
/// the editor instead.
fn key_line(question: &str, editor: bool) -> Option<String> {
    let mut out = std::io::stdout();
    // Lines before the last are written once; the last one is redrawn.
    let (above, prompt) = match question.rfind('\n') {
        Some(at) => (&question[..=at], &question[at + 1..]),
        None => ("", question),
    };
    let _ = write!(out, "{above}");
    let start = visible_len(prompt) + 1;
    let mut line = InputLine::default();
    loop {
        let room = keys::columns().saturating_sub(start + 1).max(1);
        let (shown, column) = line.view(room);
        let _ = write!(
            out,
            "\r\x1b[2K{prompt} {shown}{}",
            to_column(start + column)
        );
        let _ = out.flush();
        let key = keys::wait_key();
        match key {
            None | Some(Key::Ctrl('c')) => {
                let _ = writeln!(out);
                return None;
            }
            Some(Key::Ctrl('d')) if line.is_empty() => {
                let _ = writeln!(out);
                return None;
            }
            Some(Key::Ctrl('g')) if editor => {
                let _ = writeln!(out);
                let hint = tr!(
                    "\n# Escribe tu mensaje. Las líneas que empiezan con # no se envían.\n# Vacío, no se envía nada.\n",
                    "\n# Write your message. Lines starting with # are not sent.\n# Left empty, nothing is sent.\n"
                );
                let pause = KeyMode::pause_now();
                let written = write_in_editor(&format!("{}{hint}", line.text()));
                drop(pause);
                match written {
                    Ok(Some(text)) => return Some(text),
                    Ok(None) => {}
                    Err(e) => {
                        let _ = writeln!(out, "{} {e}", Style::for_stdout().warn("!"));
                    }
                }
                let _ = write!(out, "{above}");
            }
            Some(key) => {
                if let Edit::Submit(text) = line.edit(&key) {
                    let _ = writeln!(out);
                    return Some(text);
                }
            }
        }
    }
}

/// One key out of `options` after `question` (Enter: `default`).
fn key_choice(question: &str, options: &[char], default: Option<char>) -> Pick {
    let mut out = std::io::stdout();
    let _ = write!(out, "{question} ");
    let _ = out.flush();
    loop {
        let Some(key) = keys::wait_key() else {
            let _ = writeln!(out);
            return Pick::Closed;
        };
        match keys::pick(&key, options, default) {
            Pick::Other => continue,
            Pick::Option(c) => {
                let _ = writeln!(out, "{c}");
                return Pick::Option(c);
            }
            other => {
                let _ = writeln!(out);
                return other;
            }
        }
    }
}

/// Text shown as it was written, line by line, each line cleaned./// Text shown as it was written, line by line, each line cleaned.
fn clean_lines(text: &str) -> String {
    text.lines().map(clean).collect::<Vec<_>>().join("\n")
}

pub(crate) fn yes(line: &str) -> bool {
    matches!(
        line.trim().to_lowercase().as_str(),
        "s" | "si" | "sí" | "y" | "yes"
    )
}

/// Columns of the terminal, from `COLUMNS` (80 if unknown), kept readable.
pub(crate) fn width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|c| c.parse::<usize>().ok())
        .unwrap_or(80)
        .clamp(40, 120)
}

/// `text` wrapped to `width` columns, at most `max` lines (the last one
/// says there is more).
pub(crate) fn wrap(text: &str, width: usize, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word: String = clean(word);
            while word.chars().count() > width {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                let rest = word.chars().skip(width).collect();
                lines.push(word.chars().take(width).collect());
                word = rest;
            }
            if line.is_empty() {
                line = word;
            } else if line.chars().count() + 1 + word.chars().count() <= width {
                line.push(' ');
                line.push_str(&word);
            } else {
                lines.push(std::mem::replace(&mut line, word));
            }
        }
        lines.push(line);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    if lines.len() > max {
        lines.truncate(max);
        if let Some(last) = lines.last_mut() {
            last.push_str(" …");
        }
    }
    lines
}

/// What an agent asks to do, after its name: "editar hello.py".
fn asked(tool: &str, summary: &str) -> String {
    let what = clean(summary);
    match tool.to_lowercase().as_str() {
        "write" | "edit" | "multiedit" | "notebookedit" | "apply_patch" | "patch" => {
            tr!("editar {what}", "to edit {what}")
        }
        "bash" | "execute" | "shell" | "exec" | "command" => {
            tr!("correr `{what}`", "to run `{what}`")
        }
        _ => {
            let tool = clean(tool);
            tr!("usar {tool}: {what}", "to use {tool}: {what}")
        }
    }
}

/// A permission answered by a line or a key: `t` (or "todo", "all") allows
/// it for the rest of the task, yes allows it once, anything else denies.
fn permission_answer(line: &str) -> Decision {
    match line.trim().to_lowercase().as_str() {
        "t" | "todo" | "a" | "all" => Decision::AllowForTask,
        answer if yes(answer) => Decision::Allow,
        _ => Decision::Deny,
    }
}

fn decision_words(decision: Decision) -> String {
    match decision {
        Decision::Allow => tr!("permitido", "allowed"),
        Decision::AllowForTask => tr!(
            "permitido en el resto de esta tarea",
            "allowed for the rest of this task"
        ),
        Decision::Deny => tr!("rechazado", "denied"),
    }
}

/// A permission request as shown: who wants to do what, and its preview.
fn permission_block(s: &Style, who: &str, view: &permission::View) -> String {
    let verb = view.action.verb();
    let mut lines = Vec::new();
    if view.action == Action::Run {
        lines.push(format!(
            "  {} {}",
            s.warn("?"),
            s.bold(tr!("{who} quiere {verb}:", "{who} wants to {verb}:"))
        ));
        lines.push(format!("    {} {}", s.muted("$"), view.target));
    } else {
        let target = &view.target;
        lines.push(format!(
            "  {} {}",
            s.warn("?"),
            s.bold(tr!(
                "{who} quiere {verb} {target}",
                "{who} wants to {verb} {target}"
            ))
        ));
    }
    for line in &view.lines {
        lines.push(match line {
            Line::Added(text) => format!("    {}", s.ok(format!("+ {text}"))),
            Line::Removed(text) => format!("    {}", s.error(format!("- {text}"))),
            Line::Plain(text) => format!("      {text}"),
            Line::More(n) => format!(
                "    {}",
                s.muted(tr!("… {n} líneas más", "… {n} more lines"))
            ),
        });
    }
    lines.join("\n")
}

/// A key typed while a task is followed with single keys: what it changes
/// now (the line, the queue, the mode), or the signal it makes (an answer,
/// a stop).
fn on_typed(
    hedy: &Hedy,
    id: &TaskId,
    key: &Key,
    screen: &mut Screen,
    terminal: Option<&Terminal>,
) -> Option<Signal> {
    let s = screen.s;
    let footer = screen.footer.as_mut()?;
    let asking = footer.asking;
    match keys::on_key(key, asking, &mut footer.input) {
        Typed::Nothing => None,
        Typed::Redraw => {
            screen.draw_footer();
            None
        }
        Typed::Answer(text) => Some(Signal::Line(Some(text))),
        Typed::AllowForTask => Some(Signal::Line(Some("t".into()))),
        Typed::Stop => Some(Signal::Interrupt),
        Typed::Queue(text) => {
            queue(hedy, id, &text, screen);
            None
        }
        Typed::CycleMode => {
            let mode = next_mode(footer.mode);
            match hedy.set_task_permissions(id, mode) {
                Ok(task) => {
                    footer.mode = task.permissions;
                    let what = permission_mode_text(task.permissions);
                    screen.line(format!(
                        "{} {}",
                        s.accent("⇄"),
                        tr!("esta tarea, {what}", "this task, {what}")
                    ));
                }
                Err(e) => screen.line(format!("{} {e}", s.warn("!"))),
            }
            None
        }
        Typed::Editor => {
            let draft = footer.input.text();
            let hint = match asking {
                Asking::Plan => tr!(
                    "\n# Escribe cómo corregir el plan. Las líneas que empiezan con # no se envían.\n# Vacío, no se envía nada.\n",
                    "\n# Write how to correct the plan. Lines starting with # are not sent.\n# Left empty, nothing is sent.\n"
                ),
                Asking::Approval => tr!(
                    "\n# Escribe qué cambiar. Las líneas que empiezan con # no se envían.\n# Vacío, no se envía nada.\n",
                    "\n# Write what to change. Lines starting with # are not sent.\n# Left empty, nothing is sent.\n"
                ),
                _ => tr!(
                    "\n# Escribe tu mensaje para la IA: le llega al terminar su turno.\n# Las líneas que empiezan con # no se envían. Vacío, no se envía nada.\n",
                    "\n# Write your message for the AI: it gets it when its turn ends.\n# Lines starting with # are not sent. Left empty, nothing is sent.\n"
                ),
            };
            screen.clear();
            let written = {
                let _pause = terminal.and_then(Terminal::pause);
                write_in_editor(&format!("{draft}{hint}"))
            };
            match written {
                Ok(Some(text)) => {
                    if let Some(footer) = screen.footer.as_mut() {
                        footer.input.clear();
                    }
                    if asking == Asking::Nothing {
                        queue(hedy, id, &text, screen);
                        None
                    } else {
                        Some(Signal::Line(Some(text)))
                    }
                }
                Ok(None) => {
                    screen.line(s.muted(tr!(
                        "  (vacío: no se envió nada)",
                        "  (empty: nothing was sent)"
                    )));
                    None
                }
                Err(e) => {
                    screen.line(format!("{} {e}", s.warn("!")));
                    None
                }
            }
        }
    }
}

/// A message for the agent: queued while its turn runs (it gets it when
/// the turn ends), or sent now when it is idle.
fn queue(hedy: &Hedy, id: &TaskId, text: &str, screen: &mut Screen) {
    let s = screen.s;
    let shown = clean_lines(text).replace('\n', " ⏎ ");
    match hedy.queue_message(id, text) {
        Ok(left) if left.iter().any(|m| m.text == text.trim()) => {
            if let Some(footer) = screen.footer.as_mut() {
                footer.queued = left.len();
            }
            screen.line(s.muted(tr!("  en cola: {shown}", "  queued: {shown}")));
        }
        Ok(_) => screen.line(s.muted(tr!("  enviado: {shown}", "  sent: {shown}"))),
        Err(e) => screen.line(format!("{} {e}", s.warn("!"))),
    }
}

/// The lines of a followed task: one per step, the agent's messages dimmed,
/// and a spinner while nothing happens (only in a terminal with colors).
struct Screen {
    s: Style,
    spin: bool,
    /// A spinner frame is on the line.
    shown: bool,
    frame: usize,
    quiet_since: Instant,
    /// What the agent is doing now, for the spinner.
    doing: Option<String>,
    reads: usize,
    hidden_reads: usize,
    /// The agent's latest message: printed once something follows it, or
    /// as its last words at the end.
    held: Option<String>,
    /// The last error shown, not repeated as the agent's last words.
    error: Option<String>,
    /// The last message shown, not repeated as the agent's last words.
    shown_message: Option<String>,
    width: usize,
    /// `--json`: nothing for people on stdout; notices go to stderr.
    json: bool,
    /// With single keys: the lines under the output (what the agent does,
    /// and the line to write to it or the keys of a question).
    footer: Option<Footer>,
    /// When the footer was last drawn, so the spinner moves at its pace.
    drawn_at: Instant,
}

/// The bottom of the screen while a task is followed with single keys.
struct Footer {
    input: InputLine,
    asking: Asking,
    /// This task's permission mode, which Shift+Tab changes.
    mode: PermissionMode,
    /// Messages written here that wait for the end of the agent's turn.
    queued: usize,
    /// Lines on the screen now.
    drawn: usize,
}

/// The mode after `mode`, as Shift+Tab cycles them.
fn next_mode(mode: PermissionMode) -> PermissionMode {
    match mode {
        PermissionMode::Manual => PermissionMode::AcceptEdits,
        PermissionMode::AcceptEdits => PermissionMode::Auto,
        PermissionMode::Auto => PermissionMode::Manual,
    }
}

/// Erases `lines` drawn lines, the cursor on the last one; it ends at the
/// start of the first.
fn erase(lines: usize) -> String {
    let mut out = String::new();
    if lines > 0 {
        out.push_str("\r\x1b[2K");
        for _ in 1..lines {
            out.push_str("\x1b[1A\x1b[2K");
        }
    }
    out
}

/// `text` cut to `width` characters.
fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(width.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

impl Screen {
    fn new(json: bool) -> Self {
        let s = if json {
            Style::for_stderr()
        } else {
            Style::for_stdout()
        };
        Self {
            json,
            s,
            spin: s.enabled() && !json,
            shown: false,
            frame: 0,
            quiet_since: Instant::now(),
            doing: None,
            reads: 0,
            hidden_reads: 0,
            held: None,
            error: None,
            shown_message: None,
            width: width(),
            footer: None,
            drawn_at: Instant::now(),
        }
    }

    /// The footer for single keys, with the task's permission mode.
    fn keyed(&mut self, mode: PermissionMode) {
        self.footer = Some(Footer {
            input: InputLine::default(),
            asking: Asking::Nothing,
            mode,
            queued: 0,
            drawn: 0,
        });
    }

    /// The footer goes, for what follows the task.
    fn close_footer(&mut self) {
        self.clear();
        self.footer = None;
    }

    /// What the footer waits for now; drawn again when it changed.
    fn set_asking(&mut self, asking: Asking) {
        if let Some(footer) = self.footer.as_mut()
            && footer.asking != asking
        {
            footer.asking = asking;
            footer.input.clear();
            self.draw_footer();
        }
    }

    /// Draws the footer again, in one write.
    fn draw_footer(&mut self) {
        let s = self.s;
        let frames = crate::spinner::FRAMES;
        let frame = frames[self.frame % frames.len()];
        let doing = self
            .doing
            .clone()
            .unwrap_or_else(|| tr!("trabajando…", "working…"));
        let Some(footer) = self.footer.as_mut() else {
            return;
        };
        let width = keys::columns().saturating_sub(1).max(20);
        let mut out = erase(footer.drawn);
        let mut lines = 0;
        if footer.asking == Asking::Nothing {
            let mut label = doing;
            if footer.queued > 0 {
                let n = footer.queued;
                label.push_str(&tr!(" · {n} en cola", " · {n} queued"));
            }
            let label = fit(&label, width.saturating_sub(4));
            out.push_str(&format!("  {} {}\r\n", s.accent(frame), s.muted(label)));
            lines += 1;
        }
        let mode = permissions_word(footer.mode);
        let (prompt, hint) = match footer.asking {
            Asking::Permission => (
                tr!(
                    "  [s] sí · [N] no · [t] todo en esta tarea › ",
                    "  [y] yes · [N] no · [t] all in this task › "
                ),
                tr!("Shift+Tab: modo {mode}", "Shift+Tab: mode {mode}"),
            ),
            Asking::Plan => (
                "› ".to_owned(),
                tr!(
                    "[Enter] aprobar · escribe para corregir · Ctrl+G: editor",
                    "[Enter] approve · write to correct it · Ctrl+G: editor"
                ),
            ),
            Asking::Approval => (
                "› ".to_owned(),
                tr!(
                    "s y Enter: aprobar · escribe qué cambiar · Enter solo: no · Ctrl+G: editor",
                    "y and Enter: approve · write what to change · Enter alone: no · Ctrl+G: editor"
                ),
            ),
            Asking::Nothing => (
                "› ".to_owned(),
                tr!(
                    "escribe para dirigir · Shift+Tab: modo {mode} · Ctrl+G: editor · Ctrl+C: detener",
                    "type to steer · Shift+Tab: mode {mode} · Ctrl+G: editor · Ctrl+C: stop"
                ),
            ),
        };
        let start = prompt.chars().count();
        let room = width.saturating_sub(start).max(1);
        if footer.asking == Asking::Permission {
            out.push_str(&s.bold(&prompt));
            out.push_str(&s.muted(fit(&hint, room)));
            out.push_str(&to_column(start));
        } else if footer.input.is_empty() {
            out.push_str(&s.accent(&prompt));
            out.push_str(&s.muted(fit(&hint, room)));
            out.push_str(&to_column(start));
        } else {
            let (shown, column) = footer.input.view(room);
            out.push_str(&s.accent(&prompt));
            out.push_str(&shown);
            out.push_str(&to_column(start + column));
        }
        footer.drawn = lines + 1;
        self.drawn_at = Instant::now();
        print!("{out}");
        let _ = std::io::stdout().flush();
    }

    fn clear(&mut self) {
        if let Some(footer) = self.footer.as_mut()
            && footer.drawn > 0
        {
            print!("{}", erase(footer.drawn));
            let _ = std::io::stdout().flush();
            footer.drawn = 0;
        }
        if self.shown {
            print!("\r\x1b[2K");
            let _ = std::io::stdout().flush();
            self.shown = false;
        }
    }

    fn print(&mut self, text: impl Display) {
        self.quiet_since = Instant::now();
        if self.json {
            return;
        }
        self.clear();
        println!("{text}");
        if self.footer.is_some() {
            self.draw_footer();
        }
    }

    /// Something the user must know (nobody to ask, a stop): a step on the
    /// screen, or a line on stderr with `--json`.
    fn notice(&mut self, text: impl Display) {
        if self.json {
            eprintln!("{text}");
        } else {
            self.line(text);
        }
    }

    /// What was pending (counted reads, a message) goes out first.
    fn settle(&mut self) {
        if self.hidden_reads > 0 {
            let n = self.hidden_reads;
            let more = self.s.muted(tr!("  … y {n} más", "  … and {n} more"));
            self.print(more);
        }
        self.reads = 0;
        self.hidden_reads = 0;
        if let Some(text) = self.held.take() {
            self.message_lines(&text, MESSAGE_LINES);
        }
    }

    fn message_lines(&mut self, text: &str, max: usize) {
        self.shown_message = Some(clean_lines(text));
        let width = self.width.saturating_sub(2);
        for line in wrap(text, width, max) {
            let line = self.s.muted(format!("  {line}"));
            self.print(line);
        }
    }

    /// A step: something the agent did, or a line of Hedy's.
    fn line(&mut self, text: impl Display) {
        self.settle();
        self.print(text);
        self.doing = None;
    }

    /// A read (or a search): a few in a row are shown, the rest counted.
    fn read(&mut self, text: String) {
        // The message that led to the read goes first (reads were settled
        // when it came).
        if let Some(message) = self.held.take() {
            self.message_lines(&message, MESSAGE_LINES);
        }
        if self.reads < READS_SHOWN {
            self.reads += 1;
            let text = self.s.muted(format!("  {text}"));
            self.print(text);
        } else {
            self.hidden_reads += 1;
        }
        self.doing = None;
    }

    fn message(&mut self, text: String) {
        self.settle();
        self.held = Some(text);
        self.quiet_since = Instant::now();
    }

    /// Before a question: everything shown and no spinner.
    fn before_question(&mut self) {
        self.settle();
        self.clear();
    }

    fn tick(&mut self) {
        if self.footer.is_some() {
            if self.drawn_at.elapsed() >= TICK {
                self.frame += 1;
                self.draw_footer();
            }
            return;
        }
        if !self.spin || self.quiet_since.elapsed() < QUIET {
            return;
        }
        let frames = crate::spinner::FRAMES;
        let frame = frames[self.frame % frames.len()];
        self.frame += 1;
        let label = self
            .doing
            .clone()
            .unwrap_or_else(|| tr!("trabajando…", "working…"));
        let label: String = label.chars().take(self.width.saturating_sub(6)).collect();
        print!(
            "\r\x1b[2K  {} {}",
            self.s.accent(frame),
            self.s.muted(label)
        );
        let _ = std::io::stdout().flush();
        self.shown = true;
    }

    /// The end: pending reads, the agent's last words and the counts.
    fn end(&mut self, report: Option<&TaskReport>) {
        let held = self.held.take();
        self.settle();
        let summary = report
            .and_then(|r| r.summary.clone())
            .or(held.clone())
            .filter(|text| {
                let text = Some(clean_lines(text));
                text != self.error && text != self.shown_message
            });
        if let Some(held) = held.filter(|h| Some(h) != summary.as_ref()) {
            self.message_lines(&held, MESSAGE_LINES);
        }
        if let Some(summary) = summary {
            self.print("");
            for line in wrap(&summary, self.width, SUMMARY_LINES) {
                self.print(line);
            }
            self.print("");
        }
    }

    /// Tokens, cost (when an API key paid) and the task, under the last line.
    fn counts(&mut self, report: Option<&TaskReport>, id: &str) {
        let mut parts = Vec::new();
        if let Some(report) = report {
            let total = report.usage.total_tokens();
            if total > 0 {
                let total = tokens(total);
                parts.push(tr!("{total} tokens", "{total} tokens"));
            }
            if report.usage.cost_usd.is_some() {
                let cost = usd(report.usage.cost_usd);
                parts.push(tr!("~{cost} (API key)", "~{cost} (API key)"));
            }
        }
        parts.push(tr!("tarea {id}", "task {id}"));
        let text = self.s.muted(format!("  {}", parts.join(" · ")));
        self.print(text);
    }
}

/// What Ctrl+C does now: it goes to the followed task, ends the command
/// (at a question read on this thread, which it cannot interrupt), or is
/// left to a pager (as git does).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnInterrupt {
    Forward,
    Exit(u8),
    Ignore,
}

static ON_INTERRUPT: AtomicU8 = AtomicU8::new(0);
static EXIT_CODE: AtomicU8 = AtomicU8::new(130);
static INTERRUPTS: Mutex<Option<mpsc::Sender<Signal>>> = Mutex::new(None);

impl OnInterrupt {
    fn current() -> Self {
        match ON_INTERRUPT.load(Ordering::SeqCst) {
            1 => Self::Exit(EXIT_CODE.load(Ordering::SeqCst)),
            2 => Self::Ignore,
            _ => Self::Forward,
        }
    }

    /// Sets what Ctrl+C does and returns what it did before.
    pub(crate) fn set(self) -> Self {
        let before = Self::current();
        let mode = match self {
            Self::Forward => 0,
            Self::Exit(code) => {
                EXIT_CODE.store(code, Ordering::SeqCst);
                1
            }
            Self::Ignore => 2,
        };
        ON_INTERRUPT.store(mode, Ordering::SeqCst);
        before
    }
}

/// Catches Ctrl+C once for the whole command (a handler can only be set once).
pub(crate) fn catch_interrupts() -> Result<()> {
    static ONCE: Once = Once::new();
    let mut result = Ok(());
    ONCE.call_once(|| {
        result = ctrlc::set_handler(|| match OnInterrupt::current() {
            OnInterrupt::Forward => {
                if let Some(tx) = INTERRUPTS.lock().ok().and_then(|t| t.clone()) {
                    let _ = tx.send(Signal::Interrupt);
                }
            }
            OnInterrupt::Exit(code) => {
                // Ends without unwinding: the terminal goes back as it was first.
                crate::keys::restore();
                println!();
                std::process::exit(i32::from(code));
            }
            OnInterrupt::Ignore => {}
        });
    });
    result.context("Ctrl+C")
}

/// Hedy with its task events coming here, and Ctrl+C.
fn listen(hedy: &Hedy) -> Result<(Hedy, mpsc::Sender<Signal>, mpsc::Receiver<Signal>)> {
    let (tx, rx) = mpsc::channel();
    let hedy = hedy.clone().with_task_events(Arc::new(Forward(tx.clone())));
    if let Ok(mut interrupts) = INTERRUPTS.lock() {
        *interrupts = Some(tx.clone());
    }
    catch_interrupts()?;
    OnInterrupt::Forward.set();
    Ok((hedy, tx, rx))
}

/// A question asked in the terminal: read here, or through the thread that
/// already reads answers while a task is followed.
pub(crate) struct Prompt<'a> {
    terminal: &'a mut Terminal,
    answers: Option<&'a mpsc::Receiver<Signal>>,
}

impl<'a> Prompt<'a> {
    pub(crate) fn new(terminal: &'a mut Terminal) -> Self {
        Self {
            terminal,
            answers: None,
        }
    }

    fn following(terminal: &'a mut Terminal, answers: &'a mpsc::Receiver<Signal>) -> Self {
        Self {
            terminal,
            answers: Some(answers),
        }
    }

    /// The line typed after `question`; `None`: the input closed (Ctrl+D)
    /// or Ctrl+C.
    pub(crate) fn ask(&mut self, question: &str) -> Option<String> {
        if self.terminal.keyed() {
            return key_line(question, false);
        }
        self.terminal.show(question);
        if let Some(input) = self.terminal.input.as_mut() {
            let mut line = String::new();
            return match input.read_line(&mut line) {
                Ok(n) if n > 0 => Some(line.trim_end_matches(['\n', '\r']).to_owned()),
                _ => None,
            };
        }
        let answers = self.answers?;
        loop {
            match answers.recv() {
                Ok(Signal::Line(line)) => return line,
                Ok(Signal::Interrupt) | Err(_) => return None,
                Ok(_) => {}
            }
        }
    }

    /// A longer answer, which Ctrl+G writes in the editor (with single keys).
    fn ask_long(&mut self, question: &str) -> Option<String> {
        if self.terminal.keyed() {
            return key_line(question, true);
        }
        self.ask(question)
    }

    /// One of `options` (lowercase letters): a single key, or the first
    /// letter of the line typed. Enter picks `default`.
    pub(crate) fn choose(
        &mut self,
        question: &str,
        options: &[char],
        default: Option<char>,
    ) -> Pick {
        if self.terminal.keyed() {
            return key_choice(question, options, default);
        }
        let Some(answer) = self.ask(question) else {
            println!();
            return Pick::Closed;
        };
        let answer = answer.trim().to_lowercase();
        match answer.chars().next() {
            None => default.map_or(Pick::Leave, Pick::Option),
            Some(c) => keys::pick(&Key::Char(c), options, None),
        }
    }

    /// The terminal as it was while the guard lives (a pager, an editor).
    pub(crate) fn pause(&self) -> Option<keys::Pause> {
        self.terminal.pause()
    }

    /// Nothing else reads the keyboard, so a pager may.
    pub(crate) fn keyboard_free(&self) -> bool {
        self.terminal.input.is_some()
    }
}

/// `hedy do`: a task with one AI and the project's way of working; the
/// options change it for this task only.
pub fn run_do(
    hedy: &Hedy,
    dir: &Path,
    request: &str,
    options: TaskOptions,
    follow: Follow,
) -> Result<Outcome> {
    refuse_in_agent_session()?;
    let project = project_here(hedy, dir)?;
    if let Some(model) = &options.model {
        check_model(hedy, &project.path, options.account.as_deref(), model)?;
    }
    let terminal = Terminal::open(follow.json);
    let (hedy, tx, rx) = listen(hedy)?;
    let plan = options.plan;
    let request = NewTask {
        images: Vec::new(),
        project: project.path.clone(),
        prompt: request.to_owned(),
        mode: TaskMode::Project,
        model: options.model,
        plan_first: plan.unwrap_or(project.working.plan),
        permissions: options.permissions,
    };
    let task = match options.account.as_deref() {
        Some(account) => hedy.start_task_as(request, account)?,
        None => hedy.start_task(request)?,
    };
    // The project's way of working, and what this task changes of it.
    let mut name = working_words(&project.working, plan);
    if options.account.is_some()
        && let Ok(account) = hedy.account(task.account.as_str())
    {
        let account = clean(&account.name);
        name.push_str(&tr!(" · con {account}", " · with {account}"));
    }
    if let Some(mode) = options
        .permissions
        .filter(|m| *m != project.permission_mode)
    {
        let word = permissions_word(mode);
        name.push_str(&tr!(" · permisos: {word}", " · permissions: {word}"));
    }
    let id = task.id.clone();
    let mut terminal = terminal;
    let how = How {
        one_ai: true,
        follow,
    };
    let outcome = follow_task(&hedy, task, &name, &mut terminal, how, &tx, &rx)?;
    finish_command(&hedy, &id, outcome, &mut terminal, how, &tx, &rx)
}

/// How a task of `hedy do` works, for people: «Con plan» (it waits for your
/// OK before changing code) or «Directo», whether only this time, and the
/// checks Hedy runs after. The app's names for the presets («Tras tu OK»)
/// say less on a terminal line.
fn working_words(working: &WorkingStyle, plan: Option<bool>) -> String {
    let plan_first = plan.unwrap_or(working.plan);
    let mut words = if plan_first {
        tr!("Con plan", "With a plan")
    } else {
        tr!("Directo", "Direct")
    };
    if plan.is_some_and(|plan| plan != working.plan) {
        words.push_str(&tr!(" (solo esta vez)", " (this time only)"));
    }
    let mut checks = Vec::new();
    if working.tests {
        checks.push(tr!("tests", "tests"));
    }
    if working.e2e && working.e2e_command.is_some() {
        checks.push(tr!("e2e", "e2e"));
    }
    if working.review {
        checks.push(tr!("una revisión", "a review"));
    }
    if !checks.is_empty() {
        let checks = checks.join(&tr!(" y ", " and "));
        words.push_str(&tr!(" · luego {checks}", " · then {checks}"));
    }
    words
}

/// `hedy task say` and `hedy do -c`: a follow-up to a task, followed here
/// like `hedy do` (its session goes on where the CLI can resume it).
pub fn run_say(
    hedy: &Hedy,
    dir: &Path,
    reference: Option<&str>,
    text: &str,
    follow: Follow,
) -> Result<Outcome> {
    refuse_in_agent_session()?;
    let task = task_cmd::resolve(hedy, dir, reference)?;
    let mut terminal = Terminal::open(follow.json);
    let (hedy, tx, rx) = listen(hedy)?;
    hedy.send_message(&task.id, text)?;
    let task = hedy.task(&task.id)?;
    let short = hedy.short_task_id(&task.id);
    let name = tr!("Sigue la tarea {short}", "Going on with task {short}");
    let id = task.id.clone();
    let how = How {
        one_ai: true,
        follow,
    };
    let outcome = follow_task(&hedy, task, &name, &mut terminal, how, &tx, &rx)?;
    finish_command(&hedy, &id, outcome, &mut terminal, how, &tx, &rx)
}

/// After a followed task with one AI: its last NDJSON line, or what to do
/// next ([`after_task`]).
fn finish_command(
    hedy: &Hedy,
    id: &TaskId,
    outcome: Outcome,
    terminal: &mut Option<Terminal>,
    how: How,
    tx: &mpsc::Sender<Signal>,
    rx: &mpsc::Receiver<Signal>,
) -> Result<Outcome> {
    if how.follow.json {
        emit_ended(hedy, id, outcome);
        return Ok(outcome);
    }
    after_task(hedy, id, outcome, terminal, how, tx, rx)
}

/// After a followed task: in a terminal, one line of keys to look at its
/// diff, accept it or go on; otherwise (a script, a pipe) the commands that
/// do the same. The exit code stays the task's, unless it was accepted.
fn after_task(
    hedy: &Hedy,
    id: &TaskId,
    mut outcome: Outcome,
    terminal: &mut Option<Terminal>,
    how: How,
    tx: &mpsc::Sender<Signal>,
    rx: &mpsc::Receiver<Signal>,
) -> Result<Outcome> {
    let s = Style::for_stdout();
    let interactive = std::io::stdin().is_terminal();
    loop {
        let task = hedy.task(id)?;
        let report = hedy.task_report(id).ok();
        let ending = report.as_ref().and_then(|r| r.ending);
        let changes = report
            .as_ref()
            .and_then(|r| r.files_changed)
            .is_some_and(|n| n > 0);
        let short = hedy.short_task_id(id);
        let menu = interactive && outcome == Outcome::Done && task.status == TaskStatus::Review;
        let Some(term) = terminal.as_mut().filter(|_| menu) else {
            task_cmd::print_next_steps(&s, &task, &short, ending);
            return Ok(outcome);
        };
        let (keys, options): (String, &[char]) = if changes {
            (
                tr!(
                    "[d] diff · [a] aceptar · [c] seguir · [Q] salir ›",
                    "[d] diff · [a] accept · [c] go on · [Q] quit ›"
                ),
                &['d', 'a', 'c', 'q'],
            )
        } else {
            (
                tr!("[c] seguir · [Q] salir ›", "[c] go on · [Q] quit ›"),
                &['c', 'q'],
            )
        };
        // A question read on this thread cannot see Ctrl+C: it ends the command.
        let reads_here = term.input.is_some();
        if reads_here {
            OnInterrupt::Exit(outcome.number()).set();
        }
        let mut prompt = Prompt::following(term, rx);
        match prompt.choose(&s.command(&keys), options, Some('q')) {
            Pick::Option('d') => {
                let paged = prompt.keyboard_free();
                // The pager reads the keyboard itself.
                let _pause = prompt.pause();
                task_cmd::show_diff(hedy, &task, false, paged)?;
            }
            Pick::Option('a') => {
                match task_cmd::accept_flow(hedy, &task, None, false, Some(&mut prompt))? {
                    AcceptEnd::Accepted => return Ok(Outcome::Done),
                    AcceptEnd::Cancelled | AcceptEnd::NeedsYou | AcceptEnd::Nothing => {}
                }
            }
            Pick::Option('c') => {
                let question = if prompt.terminal.keyed() {
                    tr!(
                        "¿Qué más? (Ctrl+G: editor) ›",
                        "What else? (Ctrl+G: editor) ›"
                    )
                } else {
                    tr!("¿Qué más? ›", "What else? ›")
                };
                let text = prompt.ask_long(&question);
                let Some(text) = text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) else {
                    continue;
                };
                OnInterrupt::Forward.set();
                hedy.send_message(id, &text)?;
                let task = hedy.task(id)?;
                let name = tr!("Sigue la tarea {short}", "Going on with task {short}");
                outcome = follow_task(hedy, task, &name, terminal, how, tx, rx)?;
            }
            Pick::Option(_) | Pick::Leave | Pick::Closed => return Ok(outcome),
            Pick::Other => {}
        }
    }
}

pub fn run(
    hedy: &Hedy,
    dir: &Path,
    flow: &str,
    request: &str,
    model: Option<String>,
    permissions: Option<PermissionMode>,
    follow: Follow,
) -> Result<Outcome> {
    refuse_in_agent_session()?;
    let project = project_here(hedy, dir)?;
    let mut terminal = Terminal::open(follow.json);
    let (hedy, tx, rx) = listen(hedy)?;
    // A team's test command runs here only once the user allows it.
    let entry = hedy.flow(Some(&project.path), flow)?;
    for command in &entry.unapproved {
        let shown = clean(command);
        let Some(terminal) = terminal.as_mut() else {
            bail!(
                "{}",
                tr!(
                    "este flujo del equipo corre «{shown}»: permítelo con `hedy flow allow \"{shown}\"`",
                    "this team flow runs «{shown}»: allow it with `hedy flow allow \"{shown}\"`"
                )
            );
        };
        let answer = terminal.read_line(&tr!(
            "Este flujo del equipo corre en tu PC, aislado y sin red: {shown}\n¿Lo permites? [s/N]",
            "This team flow runs on your PC, isolated and offline: {shown}\nDo you allow it? [y/N]"
        ))?;
        if !yes(&answer) {
            bail!("{}", tr!("no se ejecutó nada", "nothing was run"));
        }
        hedy.approve_flow_command(command)?;
    }
    let task = hedy.start_flow(
        NewTask {
            images: Vec::new(),
            project: project.path.clone(),
            prompt: request.to_owned(),
            mode: TaskMode::Project,
            model,
            plan_first: false,
            permissions,
        },
        flow,
    )?;
    let name = task
        .flow
        .as_ref()
        .map(|r| r.flow.name.clone())
        .unwrap_or_default();
    let id = task.id.clone();
    let mut terminal = terminal;
    let how = How {
        one_ai: false,
        follow,
    };
    let outcome = follow_task(&hedy, task, &name, &mut terminal, how, &tx, &rx)?;
    if follow.json {
        emit_ended(&hedy, &id, outcome);
        return Ok(outcome);
    }
    let s = Style::for_stdout();
    if let Ok(task) = hedy.task(&id) {
        let ending = hedy.task_report(&id).ok().and_then(|r| r.ending);
        task_cmd::print_next_steps(&s, &task, &hedy.short_task_id(&id), ending);
    }
    Ok(outcome)
}

/// Prints the task as it goes and asks its questions here until it ends.
/// `how.one_ai`: a task with one AI, whose plan Enter approves.
fn follow_task(
    hedy: &Hedy,
    task: Task,
    name: &str,
    terminal: &mut Option<Terminal>,
    how: How,
    tx: &mpsc::Sender<Signal>,
    rx: &mpsc::Receiver<Signal>,
) -> Result<Outcome> {
    let (one_ai, json, auto_yes) = (how.one_ai, how.follow.json, how.follow.yes);
    let mut screen = Screen::new(json);
    let s = screen.s;
    if json {
        emit_started(hedy, &task);
    }
    screen.print(format!(
        "{} {}",
        s.bold(clean(name)),
        s.muted(format!("· {}", clean(&task.title)))
    ));
    let id = task.id.clone();
    let short = hedy.short_task_id(&id);
    // With single keys: a line to write to the agent under the output.
    let keyed = !json && terminal.as_ref().is_some_and(Terminal::keyed);
    if keyed {
        screen.keyed(task.permissions);
        screen.draw_footer();
    }
    // One question at a time, in the order they came.
    let mut waiting: VecDeque<(Question, String)> = VecDeque::new();
    let mut asking: Option<Question> = None;
    // Whether the run stopped on something to read (no verdict, out of rounds…).
    let mut trouble = false;
    // Who works now, to name it in a notice.
    let mut agent = String::new();
    let mut last_poll = Instant::now();
    let still_open = |question: &Question| match question {
        Question::Permission(request_id) | Question::Plan(request_id) => {
            hedy.is_permission_pending(&id, request_id) || matches!(question, Question::Plan(_))
        }
        Question::Approval => hedy
            .task(&id)
            .is_ok_and(|t| t.status == TaskStatus::WaitingApproval),
    };
    let finish = |screen: &mut Screen, status: TaskStatus, trouble: bool| -> Outcome {
        screen.close_footer();
        let report = hedy.task_report(&id).ok();
        screen.end(report.as_ref());
        let changed = report.as_ref().and_then(|r| r.files_changed);
        let ending = report.as_ref().and_then(|r| r.ending);
        let (mark, done, outcome) = match (status, trouble, ending) {
            (TaskStatus::Review, false, Some(Ending::Stopped { .. })) => (
                s.warn("■"),
                tr!(
                    "Detenida antes de terminar: la tarea queda para revisar.",
                    "Stopped before the end: the task stays for review."
                ),
                Outcome::Stopped,
            ),
            (TaskStatus::Review, false, Some(Ending::Unchanged)) => (
                s.ok("■"),
                tr!(
                    "Listo, sin cambios: no tocó ningún archivo.",
                    "Done, no changes: it did not touch any file."
                ),
                Outcome::Done,
            ),
            (TaskStatus::Review, false, _) => {
                let done = match changed {
                    Some(1) => tr!("Listo: 1 archivo cambiado.", "Done: 1 file changed."),
                    Some(n) if n > 1 => {
                        tr!("Listo: {n} archivos cambiados.", "Done: {n} files changed.")
                    }
                    _ => tr!("Listo.", "Done."),
                };
                (s.ok("■"), done, Outcome::Done)
            }
            (TaskStatus::Review, true, _) => (
                s.warn("■"),
                tr!(
                    "Se detuvo antes de terminar: lee el aviso y revisa los cambios.",
                    "It stopped before the end: read the notice and review the changes."
                ),
                Outcome::Failed,
            ),
            _ => (
                s.warn("■"),
                tr!("Se detuvo con un error.", "It stopped with an error."),
                Outcome::Failed,
            ),
        };
        screen.print(format!("{mark} {done}"));
        screen.counts(report.as_ref(), &short);
        if keyed && hedy.queued(&id).is_ok_and(|q| !q.is_empty()) {
            screen.print(s.muted(tr!(
                "  Lo que escribiste quedó en cola: envíalo con `hedy task say {short}` o desde la app.",
                "  What you wrote stays queued: send it with `hedy task say {short}` or from the app."
            )));
        }
        outcome
    };
    // Ctrl+C, Ctrl+D or a closed terminal: the task stops, nothing answered.
    let stop = |screen: &mut Screen| -> Outcome {
        let _ = hedy.stop_task(&id);
        screen.close_footer();
        screen.before_question();
        screen.print(format!(
            "\n{} {}",
            s.warn("■"),
            tr!(
                "Detenido: la tarea queda para revisar.",
                "Stopped: the task stays for review."
            )
        ));
        let report = hedy.task_report(&id).ok();
        screen.counts(report.as_ref(), &short);
        Outcome::Stopped
    };
    loop {
        if asking.is_none() {
            while let Some((question, text)) = waiting.pop_front() {
                if still_open(&question) {
                    if keyed {
                        // The question's text is on the screen: the footer asks.
                        if !text.is_empty() {
                            screen.line(&text);
                        }
                    } else {
                        screen.before_question();
                        if let Some(terminal) = terminal.as_mut() {
                            terminal.listen(tx);
                            terminal.show(&text);
                        }
                    }
                    asking = Some(question);
                    break;
                }
            }
        }
        screen.set_asking(match &asking {
            None => Asking::Nothing,
            Some(Question::Permission(_)) => Asking::Permission,
            Some(Question::Plan(_)) if one_ai => Asking::Plan,
            Some(Question::Plan(_) | Question::Approval) => Asking::Approval,
        });
        if asking.is_none() || keyed {
            screen.tick();
        }
        let signal = if keyed {
            // Keys first, on this thread, then what the task did.
            let typed = keys::read_key(KEY_WAIT)
                .and_then(|key| on_typed(hedy, &id, &key, &mut screen, terminal.as_ref()));
            match typed {
                Some(signal) => Ok(signal),
                None => rx.recv_timeout(KEY_WAIT),
            }
        } else {
            let wait = if screen.spin { TICK } else { POLL };
            rx.recv_timeout(wait)
        };
        // With `--json`, each of the task's events as it comes.
        if json
            && let Ok(Signal::Event(event_id, event)) = &signal
            && *event_id == id
        {
            emit(&event_line(&id, event));
        }
        let poll = last_poll.elapsed() >= POLL;
        if poll {
            last_poll = Instant::now();
            // A task that needs a VPN stops when it goes (docs/decisions.md §63).
            let _ = hedy.enforce_vpn();
        }
        match signal {
            Ok(Signal::Interrupt) | Ok(Signal::Line(None)) => return Ok(stop(&mut screen)),
            Ok(Signal::Line(Some(line))) => {
                screen.quiet_since = Instant::now();
                match asking.take() {
                    Some(Question::Permission(request_id)) => {
                        let decision = permission_answer(&line);
                        if keyed {
                            screen.line(s.muted(format!("  → {}", decision_words(decision))));
                        }
                        let _ = hedy.answer_permission(&id, &request_id, decision);
                    }
                    Some(Question::Plan(request_id)) => {
                        // With one AI, Enter approves and anything written corrects it.
                        let approve = yes(&line) || (one_ai && line.trim().is_empty());
                        let feedback = (!approve).then_some(line.trim());
                        if keyed {
                            let said = match feedback {
                                None => tr!("plan aprobado", "plan approved"),
                                Some("") => tr!("plan no aprobado", "plan not approved"),
                                Some(text) => {
                                    let text = clean(text);
                                    tr!("corrección: {text}", "correction: {text}")
                                }
                            };
                            screen.line(s.muted(format!("  → {said}")));
                        }
                        let _ = hedy.answer_plan(&id, &request_id, approve, feedback);
                    }
                    Some(Question::Approval) => {
                        // Anything but yes: what to change (or a plain no).
                        let feedback = line.trim();
                        let feedback =
                            (!matches!(feedback.to_lowercase().as_str(), "" | "n" | "no"))
                                .then_some(feedback);
                        if let Err(e) = hedy.answer_flow_approval(&id, yes(&line), feedback) {
                            screen.line(format!("{} {e}", s.warn("!")));
                        }
                    }
                    None => {}
                }
            }
            Ok(Signal::Event(event_id, event)) if event_id == id => match event {
                AgentEvent::PhaseStarted { agent: who, .. } if one_ai => {
                    agent = clean(&who);
                    screen.line(format!("{} {}", s.ok("▶"), s.muted(&agent)));
                }
                AgentEvent::PhaseStarted { agent: who, .. } => {
                    agent = clean(&who);
                    let role = hedy
                        .task(&id)
                        .ok()
                        .and_then(|t| Some(t.flow?.current_role()?.name.clone()))
                        .unwrap_or_default();
                    screen.line(format!(
                        "{} {} {}",
                        s.ok("▶"),
                        s.bold(clean(&role)),
                        s.muted(&agent)
                    ));
                }
                AgentEvent::Message { text } => screen.message(clean_lines(&text)),
                // What was written here while it worked reaches the agent.
                AgentEvent::UserMessage { text, .. }
                    if screen.footer.as_ref().is_some_and(|f| f.queued > 0) =>
                {
                    if let Some(footer) = screen.footer.as_mut() {
                        footer.queued = 0;
                    }
                    let mut first = clean(text.lines().next().unwrap_or(""));
                    if text.trim().lines().count() > 1 {
                        first.push_str(" ⏎ …");
                    }
                    screen.line(format!(
                        "{} {}",
                        s.ok("↳"),
                        s.muted(tr!("entregado: {first}", "delivered: {first}"))
                    ));
                }
                AgentEvent::ToolStarted { detail, .. } => {
                    screen.doing = Some(clean(&detail)).filter(|d| !d.is_empty());
                }
                AgentEvent::ToolUsed { tool, summary } => {
                    let verb = match tool.as_str() {
                        "Read" | "read" => "read".to_owned(),
                        "Glob" | "LS" | "list" => "list".to_owned(),
                        "Grep" | "search" => "search".to_owned(),
                        other => clean(other).to_lowercase(),
                    };
                    // The task's own folder comes as an empty path.
                    let what = Some(clean(&summary)).filter(|w| !w.is_empty());
                    screen.read(format!("{verb} {}", what.as_deref().unwrap_or(".")));
                }
                AgentEvent::FileEdited { path } => {
                    screen.line(format!("{} {}", s.accent("✎"), clean(&path)));
                }
                AgentEvent::CommandRun { command, .. } => {
                    screen.line(format!("{} {}", s.muted("$"), clean(&command)));
                }
                AgentEvent::TestsRun { command, passed } => {
                    let mark = if passed { s.ok("✓") } else { s.warn("✗") };
                    screen.line(format!("{mark} tests  {}", s.muted(clean(&command))));
                }
                AgentEvent::CheckRan {
                    check,
                    command,
                    passed,
                    ..
                } => {
                    let mark = if passed { s.ok("✓") } else { s.warn("✗") };
                    screen.line(format!(
                        "{mark} {:<6} {}",
                        clean(&check),
                        s.muted(clean(&command))
                    ));
                }
                AgentEvent::ChecksSkipped { reason, .. } => {
                    screen.line(format!("{} {}", s.warn("!"), clean(&reason)));
                }
                AgentEvent::ReviewRan { warnings, .. } => {
                    if warnings.is_empty() {
                        screen.line(format!(
                            "{} {}",
                            s.ok("✓"),
                            tr!("revisión: no vio errores", "review: it saw no mistakes")
                        ));
                    }
                    for w in warnings {
                        let at = w.line.map_or(w.path.clone(), |n| format!("{}:{n}", w.path));
                        screen.line(format!(
                            "{} {} {}",
                            s.warn("!"),
                            clean(&at),
                            clean(&w.message)
                        ));
                    }
                }
                AgentEvent::FlowCheck { what, passed, .. } => {
                    let (mark, word) = if passed {
                        (s.ok("✓"), tr!("pasa", "passes"))
                    } else {
                        (s.warn("✗"), tr!("no pasa", "does not pass"))
                    };
                    screen.line(format!("{mark} {} {}", clean(&what), s.muted(word)));
                }
                AgentEvent::FlowOutOfRounds { rounds, asked, .. } => {
                    screen.line(format!(
                        "{} {}",
                        s.warn("↺"),
                        tr!(
                            "Se acabaron las vueltas ({rounds}). Lo último que se pidió:",
                            "Out of rounds ({rounds}). The last thing asked:"
                        )
                    ));
                    let text: String = asked.chars().take(SHOWN).collect();
                    screen.line(format!("{}\n", clean_lines(&text)));
                }
                AgentEvent::FlowApproval { .. } => {
                    let mut shown = String::new();
                    if let Some(last) = hedy.task_board(&id).ok().and_then(|b| b.last().cloned()) {
                        let text: String = last.text.chars().take(SHOWN).collect();
                        shown =
                            format!("\n{}\n{}\n", s.bold(clean(&last.role)), clean_lines(&text));
                        screen.line(format!(
                            "\n{}\n{}\n",
                            s.bold(clean(&last.role)),
                            crate::markdown::render(&s, &clean_lines(&text))
                        ));
                    }
                    if auto_yes {
                        if let Err(e) = hedy.answer_flow_approval(&id, true, None) {
                            screen.notice(format!("{} {e}", s.warn("!")));
                        } else {
                            screen.line(format!(
                                "{} {}",
                                s.ok("✓"),
                                tr!("aprobado (--yes)", "approved (--yes)")
                            ));
                        }
                        continue;
                    }
                    if terminal.is_none() {
                        screen.notice(format!(
                            "{} {}",
                            s.warn("!"),
                            tr!(
                                "Espera tu aprobación y no hay terminal para preguntarte: respóndela en la app.",
                                "It waits for your approval and there is no terminal to ask you: answer it in the app."
                            )
                        ));
                        return Ok(Outcome::Waiting);
                    }
                    let question = if keyed {
                        String::new()
                    } else {
                        tr!(
                            "¿Lo apruebas? [s] sí · escribe qué cambiar · [Enter] no ›",
                            "Do you approve it? [y] yes · write what to change · [Enter] no ›"
                        )
                    };
                    // With `--json` the work is not on the screen: it comes with the question.
                    let question = if json {
                        format!("{shown}\n{question}")
                    } else {
                        question
                    };
                    waiting.push_back((Question::Approval, question));
                }
                AgentEvent::Plan {
                    text,
                    request_id: Some(request_id),
                } => {
                    let plan = format!("\n{}\n", clean_lines(&text));
                    screen.line(format!("\n{}\n", crate::markdown::render(&s, plan.trim())));
                    if auto_yes {
                        let _ = hedy.answer_plan(&id, &request_id, true, None);
                        screen.line(format!(
                            "{} {}",
                            s.ok("✓"),
                            tr!("plan aprobado (--yes)", "plan approved (--yes)")
                        ));
                        continue;
                    }
                    if terminal.is_none() {
                        // With no one to ask here, the plan waits: never turned down for you.
                        screen.notice(format!(
                            "{} {}",
                            s.warn("!"),
                            tr!(
                                "El plan espera tu OK y no hay terminal para preguntarte: respóndelo en la app.",
                                "The plan waits for your OK and there is no terminal to ask you: answer it in the app."
                            )
                        ));
                        return Ok(Outcome::Waiting);
                    }
                    let question = if keyed {
                        // The plan is on the screen; the footer says the keys.
                        String::new()
                    } else if one_ai {
                        tr!(
                            "[Enter] aprobar · escribe para corregir ›",
                            "[Enter] approve · write to correct it ›"
                        )
                    } else {
                        tr!(
                            "¿Apruebas el plan? [s] sí · escribe qué cambiar · [Enter] no ›",
                            "Approve the plan? [y] yes · write what to change · [Enter] no ›"
                        )
                    };
                    let question = if json {
                        format!("{plan}\n{question}")
                    } else {
                        question
                    };
                    waiting.push_back((Question::Plan(request_id), question));
                }
                AgentEvent::PermissionRequest {
                    request_id,
                    tool,
                    summary,
                    input,
                } if hedy.is_permission_pending(&id, &request_id) => {
                    let who = if agent.is_empty() {
                        tr!("La IA", "The AI")
                    } else {
                        agent.clone()
                    };
                    let what = asked(&tool, &summary);
                    if auto_yes {
                        let _ = hedy.answer_permission(&id, &request_id, Decision::Allow);
                        screen.line(format!(
                            "{} {}",
                            s.ok("✓"),
                            tr!(
                                "{who} pidió {what}: permitido (--yes)",
                                "{who} asked {what}: allowed (--yes)"
                            )
                        ));
                        continue;
                    }
                    if terminal.is_none() {
                        // Never denied for the user: the task stops unanswered.
                        let _ = hedy.stop_task(&id);
                        screen.notice(format!(
                            "{} {}",
                            s.warn("!"),
                            tr!(
                                "{who} pidió {what} y no hay terminal para preguntarte: me detuve sin responder. Sigue en la app, o vuelve a correrlo en una terminal.",
                                "{who} asked {what} and there is no terminal to ask you: stopped without answering. Go on in the app, or run it again in a terminal."
                            )
                        ));
                        let report = hedy.task_report(&id).ok();
                        screen.counts(report.as_ref(), &short);
                        return Ok(Outcome::Waiting);
                    }
                    let work_dir = hedy.task(&id).map(|t| t.work_dir()).ok();
                    let exists = |path: &str| {
                        let path = Path::new(path);
                        if path.is_absolute() {
                            path.exists()
                        } else {
                            work_dir.as_ref().is_some_and(|dir| dir.join(path).exists())
                        }
                    };
                    let view = permission::view(&tool, &summary, &input, exists);
                    let mut text = permission_block(&s, &who, &view);
                    if !keyed {
                        text.push('\n');
                        text.push_str(&tr!(
                            "  ¿Permitir? [s] sí · [N] no · [t] todo en esta tarea ›",
                            "  Allow? [y] yes · [N] no · [t] all in this task ›"
                        ));
                    }
                    waiting.push_back((Question::Permission(request_id), text));
                }
                // Answered elsewhere (the app, a rule): no longer asked here.
                AgentEvent::PermissionResolved {
                    request_id,
                    decision,
                    ..
                } => {
                    if matches!(&asking, Some(Question::Permission(r) | Question::Plan(r)) if *r == request_id)
                    {
                        asking = None;
                        if keyed {
                            screen.line(s.muted(format!("  → {}", decision_words(decision))));
                        } else {
                            screen.print("");
                        }
                    }
                }
                AgentEvent::Error { message } => {
                    trouble = true;
                    screen.error = Some(clean_lines(&message));
                    screen.line(format!("{} {}", s.warn("!"), clean(&message)));
                }
                AgentEvent::VpnLost { account } => {
                    trouble = true;
                    screen.line(format!(
                        "{} {}",
                        s.warn("!"),
                        tr!(
                            "La VPN se cayó: me detuve sin llamar a {account}. Actívala y sigue con `hedy do`.",
                            "The VPN went down: stopped without calling {account}. Turn it on and go on with `hedy do`."
                        )
                    ));
                }
                _ => {}
            },
            Ok(Signal::Updated(updated, status)) if updated == id => match status {
                TaskStatus::Review | TaskStatus::Failed => {
                    return Ok(finish(&mut screen, status, trouble));
                }
                // An approval answered in the app.
                TaskStatus::Running if matches!(asking, Some(Question::Approval)) => {
                    asking = None;
                    if !keyed {
                        screen.print("");
                    }
                }
                _ => {}
            },
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if !poll {
                    continue;
                }
                let Ok(now) = hedy.task(&id) else {
                    return Ok(Outcome::Failed);
                };
                match now.status {
                    TaskStatus::Accepted => return Ok(Outcome::Done),
                    TaskStatus::Discarded => return Ok(Outcome::Stopped),
                    TaskStatus::Review | TaskStatus::Failed => {
                        return Ok(finish(&mut screen, now.status, trouble));
                    }
                    _ => {}
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(Outcome::Failed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_wraps_to_the_width_and_says_when_it_was_cut() {
        assert_eq!(
            wrap("uno dos tres cuatro", 9, 5),
            vec!["uno dos", "tres", "cuatro"]
        );
        assert_eq!(wrap("a\n\nb\n\n", 10, 5), vec!["a", "", "b"]);
        assert_eq!(wrap("abcdefghij", 4, 5), vec!["abcd", "efgh", "ij"]);
        assert_eq!(wrap("a\nb\nc", 10, 2), vec!["a", "b …"]);
    }

    #[test]
    fn exit_codes_follow_how_the_task_ended() {
        let codes = [
            (Outcome::Done, ExitCode::from(0)),
            (Outcome::Failed, ExitCode::from(1)),
            (Outcome::Waiting, ExitCode::from(2)),
            (Outcome::Stopped, ExitCode::from(130)),
        ];
        for (outcome, code) in codes {
            assert_eq!(outcome.code(), code);
        }
    }
}
