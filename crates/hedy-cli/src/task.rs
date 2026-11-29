//! `hedy task …`: one task from the terminal, named by its short id (as
//! `hedy tasks` shows it), its full id or `last`: what it did, its diff,
//! and accepting, discarding, stopping or tidying up after it. What the app
//! does with the same use cases, so the two can be used interchangeably.

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use anyhow::Result;
use hedy_core::application::ports::MergeOutcome;
use hedy_core::application::{AppError, Hedy, LAST_TASK, LeftoverReason};
use hedy_core::domain::diff::{FileDiff, FileStatus, LineKind};
use hedy_core::domain::{Ending, Task, TaskMode, TaskStatus, task_state};
use hedy_core::tr;

use crate::commands::{age_label, refuse_in_agent_session, short_path, tokens, usd};
use crate::flow_run::{OnInterrupt, Prompt, Terminal, catch_interrupts, width, wrap, yes};
use crate::keys::Pick;
use crate::spinner;
use crate::style::{Style, pad};
use crate::team::clean;

/// Lines of the agent's last words in `hedy task show`.
const SUMMARY_LINES: usize = 24;
/// Widest `+++--` bar of `hedy task diff --stat`.
const STAT_BAR: usize = 40;

/// The task `reference` names (`last` when `None`): `last` is the newest of
/// the project `dir` is in, or of every project outside one.
pub(crate) fn resolve(hedy: &Hedy, dir: &Path, reference: Option<&str>) -> Result<Task> {
    let project = hedy.project_for(dir).ok().flatten().map(|p| p.path);
    Ok(hedy.find_task(reference.unwrap_or(LAST_TASK), project.as_deref())?)
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// What can be done next with a task, as commands: `(command, what it does)`.
pub(crate) fn next_steps(
    task: &Task,
    short: &str,
    ending: Option<Ending>,
) -> Vec<(String, String)> {
    let target = task
        .workspace
        .as_ref()
        .map(|w| clean(&w.base_branch))
        .unwrap_or_default();
    let diff = (
        format!("hedy task diff {short}"),
        tr!("ver los cambios", "see the changes"),
    );
    let accept = (
        format!("hedy task accept {short}"),
        tr!(
            "aceptarlos: commit en {target}",
            "accept them: commit on {target}"
        ),
    );
    let say = (
        format!("hedy task say {short} \"…\""),
        tr!("pedirle algo más", "ask it for something else"),
    );
    let discard = (
        format!("hedy task discard {short}"),
        tr!("descartarla", "discard it"),
    );
    let stop = (
        format!("hedy task stop {short}"),
        tr!("detenerla", "stop it"),
    );
    let copy = task.workspace.is_some() && task.mode == TaskMode::Project;
    match task.status {
        TaskStatus::Running | TaskStatus::WaitingApproval => vec![stop],
        TaskStatus::Review => match ending {
            Some(Ending::Changes) | Some(Ending::Stopped { changes: true }) => {
                vec![diff, accept, say, discard]
            }
            _ => vec![say, discard],
        },
        TaskStatus::Failed if copy => vec![diff, say, discard],
        TaskStatus::Failed => vec![say, discard],
        TaskStatus::Accepted | TaskStatus::Discarded => Vec::new(),
    }
}

/// The next steps, then the app as the other way to do them.
pub(crate) fn print_next_steps(s: &Style, task: &Task, short: &str, ending: Option<Ending>) {
    let steps = next_steps(task, short, ending);
    if steps.is_empty() {
        return;
    }
    print_steps(s, &steps);
    let app = if matches!(
        task.status,
        TaskStatus::Running | TaskStatus::WaitingApproval
    ) {
        tr!(
            "Su plan o sus permisos se responden donde corre, o en la app de Hedy.",
            "Its plan or permissions are answered where it runs, or in the Hedy app."
        )
    } else {
        tr!(
            "O revísala en la app de Hedy.",
            "Or review it in the Hedy app."
        )
    };
    println!("  {}", s.muted(app));
}

/// «Siguiente:» and each command beside what it does.
pub(crate) fn print_steps(s: &Style, steps: &[(String, String)]) {
    if steps.is_empty() {
        return;
    }
    println!("\n  {}", s.bold(tr!("Siguiente:", "Next:")));
    let widest = steps
        .iter()
        .map(|(c, _)| c.chars().count())
        .max()
        .unwrap_or(0);
    for (command, what) in steps {
        let len = command.chars().count();
        println!(
            "    {}  {}",
            pad(&s.command(command), len, widest),
            s.muted(what)
        );
    }
}

/// A project by its name (its folder, if no longer registered).
fn project_label(hedy: &Hedy, path: &Path) -> String {
    hedy.project_for(path)
        .ok()
        .flatten()
        .filter(|p| p.path == path)
        .map(|p| p.name)
        .unwrap_or_else(|| short_path(path))
}

/// `hedy task show`: what a task is, did and spent, and what comes next.
pub fn show(hedy: &Hedy, dir: &Path, reference: Option<&str>) -> Result<()> {
    let task = resolve(hedy, dir, reference)?;
    let s = Style::for_stdout();
    let events = hedy.task_events(&task.id)?;
    let report = hedy.task_report(&task.id)?;
    let short = hedy.short_task_id(&task.id);
    let state = match report.ending {
        Some(ending) => ending.label(),
        None => task_state(&task, &events).label(),
    };
    let account = hedy.account(task.account.as_str()).ok();
    let mut who = match &account {
        Some(a) => format!("{} {}", s.chip(a.color), a.name),
        None => task.account.to_string(),
    };
    if let Some(model) = &task.model {
        who.push_str(&s.muted(format!(" ({})", clean(model))));
    }
    let age = age_label(now_secs() - task.created_at);
    println!("{}", s.bold(clean(&task.title)));
    println!(
        "  {}",
        [
            s.command(&short),
            s.bold(state),
            who,
            s.muted(project_label(hedy, &task.project)),
            s.muted(age),
        ]
        .join(&s.muted(" · "))
    );
    match (&task.workspace, task.status) {
        (Some(ws), status) if !status.is_closed() => {
            let copy = ws
                .worktree
                .strip_prefix(&task.project)
                .unwrap_or(&ws.worktree)
                .display()
                .to_string();
            let (branch, base) = (clean(&ws.branch), clean(&ws.base_branch));
            println!(
                "  {}",
                s.muted(tr!(
                    "rama {branch} (desde {base}) · copia {copy}",
                    "branch {branch} (from {base}) · copy {copy}"
                ))
            );
        }
        _ => {}
    }
    if let Some(ship) = task
        .ship
        .as_ref()
        .filter(|_| task.status == TaskStatus::Accepted)
    {
        let branch = clean(&ship.branch);
        let subject = clean(ship.message.lines().next().unwrap_or(""));
        println!(
            "  {}",
            s.muted(tr!(
                "integrada en {branch}: «{subject}»",
                "merged into {branch}: «{subject}»"
            ))
        );
    }
    let mut counts = Vec::new();
    match report.files_changed {
        Some(1) => counts.push(tr!("1 archivo cambiado", "1 file changed")),
        Some(n) => counts.push(tr!("{n} archivos cambiados", "{n} files changed")),
        None => {}
    }
    let total = report.usage.total_tokens();
    if total > 0 {
        let total = tokens(total);
        counts.push(tr!("{total} tokens", "{total} tokens"));
    }
    if report.usage.cost_usd.is_some() {
        let cost = usd(report.usage.cost_usd);
        counts.push(tr!("~{cost} (API key)", "~{cost} (API key)"));
    }
    if !counts.is_empty() {
        println!("  {}", s.muted(counts.join(" · ")));
    }
    if let Some(summary) = &report.summary {
        println!();
        for line in wrap(summary, width().saturating_sub(2), SUMMARY_LINES) {
            println!("  {line}");
        }
    }
    print_next_steps(&s, &task, &short, report.ending);
    Ok(())
}

/// `hedy task diff`: through the pager in a terminal (as git), plain in a pipe.
pub fn diff(
    hedy: &Hedy,
    dir: &Path,
    reference: Option<&str>,
    stat: bool,
    no_pager: bool,
) -> Result<()> {
    let task = resolve(hedy, dir, reference)?;
    let paged = !no_pager && std::io::stdout().is_terminal();
    show_diff(hedy, &task, stat, paged)
}

/// A task's changes, whole or as counts per file.
pub(crate) fn show_diff(hedy: &Hedy, task: &Task, stat: bool, paged: bool) -> Result<()> {
    let s = Style::for_stdout();
    if task.status.is_closed() {
        let text = match (&task.ship, task.status) {
            (Some(ship), TaskStatus::Accepted) => {
                let branch = clean(&ship.branch);
                tr!(
                    "Ya está aceptada: sus cambios están en {branch} (`git log {branch}`).",
                    "It is already accepted: its changes are on {branch} (`git log {branch}`)."
                )
            }
            _ => tr!(
                "Está cerrada: no le quedan cambios por revisar.",
                "It is closed: it has no changes left to review."
            ),
        };
        println!("{}", s.muted(text));
        return Ok(());
    }
    let files = hedy.task_diff(&task.id)?;
    if files.is_empty() {
        println!(
            "{}",
            s.muted(tr!(
                "Sin cambios: la tarea no tocó ningún archivo.",
                "No changes: the task did not touch any file."
            ))
        );
        return Ok(());
    }
    let text = if stat {
        render_stat(&s, &files)
    } else {
        render_diff(&s, &files)
    };
    if paged {
        page(&text)
    } else {
        print!("{text}");
        Ok(())
    }
}

/// A line of a file as it can be shown: no escape sequences, no carriage
/// return (a file can carry anything).
fn shown_line(text: &str) -> String {
    text.trim_end_matches('\r')
        .chars()
        .map(|c| if c.is_control() && c != '\t' { '?' } else { c })
        .collect()
}

/// The diff as git prints it, colored the same way.
pub(crate) fn render_diff(s: &Style, files: &[FileDiff]) -> String {
    let mut out = String::new();
    for file in files {
        let path = shown_line(&file.path);
        let old = shown_line(file.old_path.as_deref().unwrap_or(&file.path));
        out.push_str(&s.bold(format!("diff --git a/{old} b/{path}")));
        out.push('\n');
        match file.status {
            FileStatus::Added => out.push_str(&format!("{}\n", s.bold("new file"))),
            FileStatus::Deleted => out.push_str(&format!("{}\n", s.bold("deleted file"))),
            FileStatus::Renamed => out.push_str(&format!(
                "{}\n{}\n",
                s.bold(format!("rename from {old}")),
                s.bold(format!("rename to {path}"))
            )),
            FileStatus::Modified => {}
        }
        if file.binary {
            out.push_str(&format!("Binary files a/{old} and b/{path} differ\n"));
            continue;
        }
        let from = if file.status == FileStatus::Added {
            "/dev/null".to_owned()
        } else {
            format!("a/{old}")
        };
        let to = if file.status == FileStatus::Deleted {
            "/dev/null".to_owned()
        } else {
            format!("b/{path}")
        };
        if !file.hunks.is_empty() {
            out.push_str(&format!(
                "{}\n{}\n",
                s.bold(format!("--- {from}")),
                s.bold(format!("+++ {to}"))
            ));
        }
        for hunk in &file.hunks {
            out.push_str(&s.command(shown_line(&hunk.header)));
            out.push('\n');
            for line in &hunk.lines {
                let text = shown_line(&line.text);
                let line = match line.kind {
                    LineKind::Context => format!(" {text}"),
                    LineKind::Added => s.ok(format!("+{text}")),
                    LineKind::Removed => s.error(format!("-{text}")),
                };
                out.push_str(&line);
                out.push('\n');
            }
        }
    }
    out
}

/// One line per file with its counts and a `+++--` bar, and the totals.
pub(crate) fn render_stat(s: &Style, files: &[FileDiff]) -> String {
    let widest = files
        .iter()
        .map(|f| shown_line(&f.path).chars().count())
        .max()
        .unwrap_or(0);
    let most = files
        .iter()
        .map(|f| f.additions + f.deletions)
        .max()
        .unwrap_or(0)
        .max(1) as usize;
    let mut out = String::new();
    for file in files {
        let path = shown_line(&file.path);
        let len = path.chars().count();
        let changed = (file.additions + file.deletions) as usize;
        let count = if file.binary {
            "Bin".to_owned()
        } else {
            changed.to_string()
        };
        let scale = |n: u32| {
            let n = n as usize;
            if most <= STAT_BAR {
                n
            } else {
                (n * STAT_BAR).div_ceil(most)
            }
        };
        let bar = format!(
            "{}{}",
            s.ok("+".repeat(scale(file.additions))),
            s.error("-".repeat(scale(file.deletions)))
        );
        out.push_str(&format!(
            " {} | {count:>5} {bar}\n",
            pad(&path, len, widest)
        ));
    }
    let files_count = files.len();
    let added: u32 = files.iter().map(|f| f.additions).sum();
    let removed: u32 = files.iter().map(|f| f.deletions).sum();
    let total = if files_count == 1 {
        tr!(" 1 archivo cambiado", " 1 file changed")
    } else {
        tr!(
            " {files_count} archivos cambiados",
            " {files_count} files changed"
        )
    };
    out.push_str(&tr!(
        "{total}, {added} inserciones(+), {removed} borrados(-)\n",
        "{total}, {added} insertions(+), {removed} deletions(-)\n"
    ));
    out
}

/// Text through the user's pager (`GIT_PAGER`, `PAGER`, else `less`), as
/// git: `LESS=FRX` when unset, so a short diff just prints. Ctrl+C is the
/// pager's while it runs.
fn page(text: &str) -> Result<()> {
    let pager = ["GIT_PAGER", "PAGER"]
        .iter()
        .find_map(|var| std::env::var(var).ok())
        .unwrap_or_else(|| "less".to_owned());
    let pager = pager.trim();
    if pager.is_empty() || pager == "cat" {
        print!("{text}");
        return Ok(());
    }
    let mut command = Command::new("sh");
    command.arg("-c").arg(pager).stdin(Stdio::piped());
    if std::env::var_os("LESS").is_none() {
        command.env("LESS", "FRX");
    }
    if std::env::var_os("LV").is_none() {
        command.env("LV", "-c");
    }
    let _ = std::io::stdout().flush();
    let Ok(mut child) = command.spawn() else {
        print!("{text}");
        return Ok(());
    };
    catch_interrupts()?;
    let before = OnInterrupt::Ignore.set();
    if let Some(mut stdin) = child.stdin.take() {
        // A pager closed early (`q`) closes the pipe: not an error.
        let _ = stdin.write_all(text.as_bytes());
    }
    let _ = child.wait();
    before.set();
    Ok(())
}

/// How accepting went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AcceptEnd {
    Accepted,
    Cancelled,
    /// Something only the user can sort out (a conflict, the main folder on
    /// another branch, no terminal to confirm): what to do was printed.
    NeedsYou,
    /// Nothing to accept.
    Nothing,
}

impl AcceptEnd {
    fn code(self) -> ExitCode {
        match self {
            Self::Accepted | Self::Cancelled => ExitCode::SUCCESS,
            Self::NeedsYou => ExitCode::from(2),
            Self::Nothing => ExitCode::FAILURE,
        }
    }
}

/// "Aceptar" as in the app: what will happen, the commit message (the
/// proposed one, the user's, or one the task's account suggests), then the
/// merge, which removes the task's copy and branch.
pub(crate) fn accept_flow(
    hedy: &Hedy,
    task: &Task,
    message: Option<String>,
    skip_confirm: bool,
    mut prompt: Option<&mut Prompt>,
) -> Result<AcceptEnd> {
    let s = Style::for_stdout();
    let short = hedy.short_task_id(&task.id);
    let preview = hedy.accept_preview(&task.id)?;
    let target = clean(&preview.target_branch);
    let files = preview.files;
    let (added, removed) = (preview.additions, preview.deletions);
    let what = if files == 1 {
        tr!("1 archivo", "1 file")
    } else {
        tr!("{files} archivos", "{files} files")
    };
    println!(
        "\n{} {}",
        s.bold(tr!("Aceptar", "Accept")),
        s.muted(format!("· {} ({short})", clean(&task.title)))
    );
    println!(
        "  {what} · {} {} → {}",
        s.ok(format!("+{added}")),
        s.error(format!("−{removed}")),
        s.bold(&target)
    );
    if let Some(run) = &preview.tests {
        let mark = if run.passed {
            s.ok("✓")
        } else {
            s.warn("✗")
        };
        println!("  {mark} tests  {}", s.muted(clean(&run.command)));
    }
    for check in &preview.checks {
        let mark = if check.passed {
            s.ok("✓")
        } else {
            s.warn("✗")
        };
        println!(
            "  {mark} {:<6} {}",
            clean(&check.check),
            s.muted(clean(&check.command))
        );
    }
    if let Some(warnings) = preview.review.as_ref().filter(|w| !w.is_empty()) {
        let n = warnings.len();
        println!(
            "  {} {}",
            s.warn("!"),
            tr!(
                "la revisión dejó {n} aviso(s): míralos en la app o con `hedy review --task {short}`",
                "the review left {n} warning(s): see them in the app or with `hedy review --task {short}`"
            )
        );
    }
    if files == 0 {
        println!(
            "{} {}",
            s.warn("!"),
            tr!(
                "No hay cambios que aceptar: descártala con `hedy task discard {short}`.",
                "There are no changes to accept: discard it with `hedy task discard {short}`."
            )
        );
        return Ok(AcceptEnd::Nothing);
    }
    let project = crate::style::tilde(&task.project);
    if let Some(on) = &preview.branch_off {
        let (on, branch) = (clean(on), clean(&preview.branch));
        println!(
            "{} {}",
            s.warn("!"),
            tr!(
                "Su copia está en la rama {on}, no en la suya ({branch}): pídele que vuelva con `hedy task say {short} \"vuelve a la rama {branch}\"`.",
                "Its copy is on branch {on}, not its own ({branch}): ask it to go back with `hedy task say {short} \"go back to branch {branch}\"`."
            )
        );
        return Ok(AcceptEnd::NeedsYou);
    }
    if let Some(current) = preview
        .checkout_branch
        .as_ref()
        .filter(|b| **b != preview.target_branch)
    {
        let current = clean(current);
        println!(
            "{} {}",
            s.warn("!"),
            tr!(
                "Tu carpeta principal está en la rama «{current}», no en «{target}»: cámbiate con `git -C {project} switch {target}` y vuelve a correr `hedy task accept {short}`.",
                "Your main folder is on branch «{current}», not «{target}»: switch with `git -C {project} switch {target}` and run `hedy task accept {short}` again."
            )
        );
        return Ok(AcceptEnd::NeedsYou);
    }
    let mut message = message
        .map(|m| m.trim().to_owned())
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| preview.message.clone());
    loop {
        println!();
        for line in message.lines() {
            println!("  {}", s.bold(clean(line)));
        }
        println!();
        if skip_confirm {
            break;
        }
        let Some(prompt) = prompt.as_deref_mut() else {
            println!(
                "{} {}",
                s.warn("!"),
                tr!(
                    "Sin terminal para confirmarlo: acéptala con `hedy task accept {short} --yes` (y `-m \"…\"` para otro mensaje).",
                    "No terminal to confirm it: accept it with `hedy task accept {short} --yes` (and `-m \"…\"` for another message)."
                )
            );
            return Ok(AcceptEnd::NeedsYou);
        };
        let keys = tr!(
            "[Enter] aceptar · e escribir otro mensaje · r sugerir con IA · q cancelar ›",
            "[Enter] accept · e write another message · r suggest with AI · q cancel ›"
        );
        match prompt.choose(&s.muted(keys), &['a', 'e', 'r', 'q'], Some('a')) {
            Pick::Option('a') => break,
            Pick::Option('e') => {
                let typed = prompt.ask(&tr!("Mensaje ›", "Message ›"));
                if let Some(typed) = typed.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) {
                    message = typed;
                }
            }
            Pick::Option('r') => {
                let suggested = spinner::while_running(
                    &tr!(
                        "Pidiendo un mensaje a la cuenta de la tarea (gasta unos pocos tokens)…",
                        "Asking the task's account for a message (spends a few tokens)…"
                    ),
                    || hedy.suggest_commit_message(&task.id),
                );
                match suggested {
                    Ok(suggested) => message = suggested,
                    Err(e) => println!("{} {e}", s.warn("!")),
                }
            }
            Pick::Option(_) | Pick::Leave | Pick::Closed => {
                println!(
                    "{}",
                    s.muted(tr!(
                        "Cancelado: no se aceptó nada.",
                        "Cancelled: nothing was accepted."
                    ))
                );
                return Ok(AcceptEnd::Cancelled);
            }
            Pick::Other => {}
        }
    }
    match hedy.accept_task_with(&task.id, Some(&message)) {
        Ok(done) => {
            let subject = clean(message.lines().next().unwrap_or(""));
            let commit = done
                .merge
                .as_ref()
                .map(|m| m.after.chars().take(7).collect::<String>())
                .map(|c| format!(" ({c})"))
                .unwrap_or_default();
            println!(
                "{} {}",
                s.ok("✔"),
                tr!(
                    "Aceptada: «{subject}» está en {target}{commit}. Se borraron su copia y su rama.",
                    "Accepted: «{subject}» is on {target}{commit}. Its copy and branch were removed."
                )
            );
            Ok(AcceptEnd::Accepted)
        }
        Err(AppError::MergeBlocked { reason, .. }) => {
            let todo = match reason {
                MergeOutcome::NotOnBase { current } => {
                    let current = clean(&current);
                    tr!(
                        "tu carpeta principal está en la rama «{current}»: cámbiate con `git -C {project} switch {target}` y vuelve a correr `hedy task accept {short}`",
                        "your main folder is on branch «{current}»: switch with `git -C {project} switch {target}` and run `hedy task accept {short}` again"
                    )
                }
                MergeOutcome::Dirty => tr!(
                    "tu carpeta principal tiene cambios sin commit: haz commit o `git -C {project} stash` y vuelve a correr `hedy task accept {short}`",
                    "your main folder has uncommitted changes: commit them or `git -C {project} stash` and run `hedy task accept {short}` again"
                ),
                MergeOutcome::Conflict | MergeOutcome::Merged => tr!(
                    "sus cambios chocan con {target}: pídele que lo integre con `hedy task say {short} \"integra {target} y resuelve los conflictos\"`, o resuélvelo en la app",
                    "its changes clash with {target}: ask it to bring it in with `hedy task say {short} \"merge {target} and solve the conflicts\"`, or solve it in the app"
                ),
            };
            println!(
                "{} {}",
                s.warn("!"),
                tr!("No se integró: {todo}.", "Not merged: {todo}.")
            );
            Ok(AcceptEnd::NeedsYou)
        }
        Err(e @ AppError::CopyOnAnotherBranch { .. }) => {
            println!("{} {e}", s.warn("!"));
            Ok(AcceptEnd::NeedsYou)
        }
        Err(e) => Err(e.into()),
    }
}

/// `hedy task accept`: exit code 0 accepted (or cancelled by you), 1 an
/// error, 2 something only you can sort out (printed).
pub fn accept(
    hedy: &Hedy,
    dir: &Path,
    reference: Option<&str>,
    message: Option<String>,
    skip_confirm: bool,
) -> Result<ExitCode> {
    refuse_in_agent_session()?;
    let task = resolve(hedy, dir, reference)?;
    let mut terminal = Terminal::interactive();
    let mut prompt = terminal.as_mut().map(Prompt::new);
    Ok(accept_flow(hedy, &task, message, skip_confirm, prompt.as_mut())?.code())
}

/// `hedy task discard`: its copy and branch go, after asking.
pub fn discard(
    hedy: &Hedy,
    dir: &Path,
    reference: Option<&str>,
    skip_confirm: bool,
) -> Result<ExitCode> {
    refuse_in_agent_session()?;
    let task = resolve(hedy, dir, reference)?;
    let s = Style::for_stdout();
    let short = hedy.short_task_id(&task.id);
    if task.status.is_closed() {
        return Err(AppError::TaskClosed(task.id).into());
    }
    if !skip_confirm {
        let Some(mut terminal) = Terminal::interactive() else {
            println!(
                "{} {}",
                s.warn("!"),
                tr!(
                    "Sin terminal para confirmarlo: descártala con `hedy task discard {short} --yes`.",
                    "No terminal to confirm it: discard it with `hedy task discard {short} --yes`."
                )
            );
            return Ok(ExitCode::from(2));
        };
        let files = hedy
            .task_report(&task.id)
            .ok()
            .and_then(|r| r.files_changed)
            .unwrap_or(0);
        let title = clean(&task.title);
        let question = if files > 0 {
            tr!(
                "¿Descartar «{title}» ({short})? Se borran su copia y su rama, con {files} archivo(s) cambiado(s). [s/N]",
                "Discard «{title}» ({short})? Its copy and branch go, with {files} changed file(s). [y/N]"
            )
        } else {
            tr!(
                "¿Descartar «{title}» ({short})? [s/N]",
                "Discard «{title}» ({short})? [y/N]"
            )
        };
        let answer = Prompt::new(&mut terminal).ask(&question);
        if !answer.as_deref().is_some_and(yes) {
            println!(
                "{}",
                s.muted(tr!("No se descartó nada.", "Nothing was discarded."))
            );
            return Ok(ExitCode::SUCCESS);
        }
    }
    hedy.discard_task(&task.id)?;
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "Descartada: se borraron su copia y su rama.",
            "Discarded: its copy and branch were removed."
        )
    );
    Ok(ExitCode::SUCCESS)
}

/// `hedy task revert`: files of a task go back to how they are on its base
/// branch, after asking; the rest of its changes stay.
pub fn revert(
    hedy: &Hedy,
    dir: &Path,
    reference: Option<&str>,
    files: &[String],
    skip_confirm: bool,
) -> Result<ExitCode> {
    refuse_in_agent_session()?;
    let task = resolve(hedy, dir, reference)?;
    let s = Style::for_stdout();
    let short = hedy.short_task_id(&task.id);
    if task.status.is_closed() {
        return Err(AppError::TaskClosed(task.id).into());
    }
    let files: Vec<&str> = files.iter().map(|f| f.trim_start_matches("./")).collect();
    if !skip_confirm {
        let list = files.join(" ");
        let Some(mut terminal) = Terminal::interactive() else {
            println!(
                "{} {}",
                s.warn("!"),
                tr!(
                    "Sin terminal para confirmarlo: reviértelos con `hedy task revert {list} -t {short} --yes`.",
                    "No terminal to confirm it: revert them with `hedy task revert {list} -t {short} --yes`."
                )
            );
            return Ok(ExitCode::from(2));
        };
        let base = task
            .workspace
            .as_ref()
            .map_or_else(String::new, |w| w.base_branch.clone());
        let question = tr!(
            "¿Revertir {list} en la tarea {short}? Vuelven a como están en {base}. [s/N]",
            "Revert {list} in task {short}? They go back to how they are on {base}. [y/N]"
        );
        let answer = Prompt::new(&mut terminal).ask(&question);
        if !answer.as_deref().is_some_and(yes) {
            println!(
                "{}",
                s.muted(tr!("No se revirtió nada.", "Nothing was reverted."))
            );
            return Ok(ExitCode::SUCCESS);
        }
    }
    let mut left = 0;
    for file in files {
        left = hedy.revert_task_change(&task.id, file, None)?.len();
        println!(
            "{} {}",
            s.ok("✔"),
            tr!("Revertido: {file}", "Reverted: {file}")
        );
    }
    println!(
        "{}",
        s.muted(tr!(
            "Quedan {left} archivo(s) cambiado(s) en la tarea: `hedy task diff {short}`.",
            "{left} changed file(s) left in the task: `hedy task diff {short}`."
        ))
    );
    Ok(ExitCode::SUCCESS)
}

/// `hedy task stop`: the task stops and stays for review.
pub fn stop(hedy: &Hedy, dir: &Path, reference: Option<&str>) -> Result<()> {
    let task = resolve(hedy, dir, reference)?;
    let s = Style::for_stdout();
    let short = hedy.short_task_id(&task.id);
    if task.status.is_closed() {
        return Err(AppError::TaskClosed(task.id).into());
    }
    if !matches!(
        task.status,
        TaskStatus::Running | TaskStatus::WaitingApproval
    ) {
        println!(
            "{}",
            s.muted(tr!(
                "No estaba en marcha: nada que detener (`hedy task show {short}`).",
                "It was not running: nothing to stop (`hedy task show {short}`)."
            ))
        );
        return Ok(());
    }
    hedy.stop_task(&task.id)?;
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "Detenida: queda para revisar con `hedy task show {short}`.",
            "Stopped: it stays for review with `hedy task show {short}`."
        )
    );
    Ok(())
}

fn reason_label(reason: LeftoverReason) -> String {
    match reason {
        LeftoverReason::Accepted => tr!("aceptada", "accepted"),
        LeftoverReason::Discarded => tr!("descartada", "discarded"),
        LeftoverReason::Gone => tr!("sin tarea", "no task"),
    }
}

/// `hedy task prune`: copies and branches closed or gone tasks left.
pub fn prune(hedy: &Hedy, skip_confirm: bool) -> Result<ExitCode> {
    refuse_in_agent_session()?;
    let s = Style::for_stdout();
    let found = hedy.task_leftovers()?;
    let print_kept = |kept: &[(std::path::PathBuf, String)]| {
        if kept.is_empty() {
            return;
        }
        println!(
            "\n  {}",
            s.muted(tr!(
                "Se quedan, con trabajo sin integrar de ninguna tarea (bórralas tú con `git branch -D` si no las necesitas):",
                "Kept, with work of no task that is not merged (delete them yourself with `git branch -D` if you do not need them):"
            ))
        );
        for (project, branch) in kept {
            println!("    {}  {}", s.muted(short_path(project)), clean(branch));
        }
    };
    if found.found.is_empty() {
        println!(
            "{}",
            tr!(
                "Nada que limpiar: ninguna tarea cerrada dejó copias ni ramas.",
                "Nothing to tidy: no closed task left copies or branches."
            )
        );
        print_kept(&found.kept);
        return Ok(ExitCode::SUCCESS);
    }
    println!(
        "{}",
        s.bold(tr!(
            "Lo que dejaron tareas cerradas o que ya no existen:",
            "What closed or gone tasks left behind:"
        ))
    );
    for leftover in &found.found {
        let copy = leftover
            .worktree
            .as_ref()
            .map(|w| {
                w.strip_prefix(&leftover.project)
                    .unwrap_or(w)
                    .display()
                    .to_string()
            })
            .map(|w| tr!("copia {w}", "copy {w}"));
        let branch = leftover.branch.as_ref().map(|b| {
            let b = clean(b);
            tr!("rama {b}", "branch {b}")
        });
        let parts: Vec<String> = copy.into_iter().chain(branch).collect();
        println!(
            "  {}  {}  {}",
            s.muted(project_label(hedy, &leftover.project)),
            parts.join(" · "),
            s.muted(format!("({})", reason_label(leftover.reason)))
        );
    }
    print_kept(&found.kept);
    if !skip_confirm {
        let Some(mut terminal) = Terminal::interactive() else {
            println!(
                "\n{} {}",
                s.warn("!"),
                tr!(
                    "Sin terminal para confirmarlo: bórralas con `hedy task prune --yes`.",
                    "No terminal to confirm it: remove them with `hedy task prune --yes`."
                )
            );
            return Ok(ExitCode::from(2));
        };
        let answer =
            Prompt::new(&mut terminal).ask(&tr!("\n¿Las borro? [s/N]", "\nRemove them? [y/N]"));
        if !answer.as_deref().is_some_and(yes) {
            println!(
                "{}",
                s.muted(tr!("No se borró nada.", "Nothing was removed."))
            );
            return Ok(ExitCode::SUCCESS);
        }
    }
    let pruned = hedy.prune_task_leftovers()?;
    let copies = pruned
        .removed
        .iter()
        .filter(|l| l.worktree.is_some())
        .count();
    let branches = pruned.removed.iter().filter(|l| l.branch.is_some()).count();
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "Listo: {copies} copia(s) y {branches} rama(s) borradas.",
            "Done: {copies} copy(ies) and {branches} branch(es) removed."
        )
    );
    for (leftover, error) in &pruned.failed {
        let what = leftover
            .branch
            .clone()
            .or_else(|| leftover.worktree.as_ref().map(|w| w.display().to_string()))
            .unwrap_or_default();
        println!("{} {}: {}", s.warn("!"), clean(&what), clean(error));
    }
    Ok(if pruned.failed.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hedy_core::domain::diff::{DiffLine, Hunk};

    fn file(path: &str, status: FileStatus, lines: &[(LineKind, &str)]) -> FileDiff {
        let additions = lines.iter().filter(|l| l.0 == LineKind::Added).count() as u32;
        let deletions = lines.iter().filter(|l| l.0 == LineKind::Removed).count() as u32;
        FileDiff {
            path: path.into(),
            old_path: None,
            status,
            additions,
            deletions,
            binary: false,
            hunks: vec![Hunk {
                header: "@@ -1,2 +1,2 @@".into(),
                lines: lines
                    .iter()
                    .map(|(kind, text)| DiffLine {
                        kind: *kind,
                        old_line: None,
                        new_line: None,
                        text: (*text).into(),
                    })
                    .collect(),
            }],
        }
    }

    #[test]
    fn a_diff_reads_like_git_and_never_carries_escape_sequences() {
        let files = [
            file(
                "app.py",
                FileStatus::Modified,
                &[
                    (LineKind::Context, "def a():"),
                    (LineKind::Removed, "    return 1"),
                    (LineKind::Added, "    return 2\x1b[31m\r"),
                ],
            ),
            file("nuevo.py", FileStatus::Added, &[(LineKind::Added, "x = 1")]),
        ];
        let text = render_diff(&Style::plain(), &files);
        assert_eq!(
            text,
            "diff --git a/app.py b/app.py\n--- a/app.py\n+++ b/app.py\n@@ -1,2 +1,2 @@\n def a():\n-    return 1\n+    return 2?[31m\n\
diff --git a/nuevo.py b/nuevo.py\nnew file\n--- /dev/null\n+++ b/nuevo.py\n@@ -1,2 +1,2 @@\n+x = 1\n"
        );
        let colored = render_diff(&Style::colored(), &files);
        assert!(colored.contains("\x1b[38;2;158;206;106m+x = 1\x1b[0m"));
        assert!(colored.contains("\x1b[38;2;247;118;142m-    return 1\x1b[0m"));
    }

    #[test]
    fn the_stat_counts_each_file_and_the_total() {
        let files = [
            file(
                "app.py",
                FileStatus::Modified,
                &[(LineKind::Removed, "a"), (LineKind::Added, "b")],
            ),
            file("src/nuevo.py", FileStatus::Added, &[(LineKind::Added, "x")]),
        ];
        let text = render_stat(&Style::plain(), &files);
        assert!(text.contains(" app.py       |     2 +-\n"), "{text}");
        assert!(text.contains(" src/nuevo.py |     1 +\n"), "{text}");
        assert!(
            text.ends_with("2 insertions(+), 1 deletions(-)\n")
                || text.ends_with("2 inserciones(+), 1 borrados(-)\n"),
            "{text}"
        );
    }
}
