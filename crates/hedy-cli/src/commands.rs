//! One function per command. They call use cases on [`Hedy`] and render results.

use std::io::{BufRead, IsTerminal};
use std::path::Path;

use anyhow::{Result, bail};
use chrono::Timelike;
use hedy_core::application::{
    AccountStatus, CheckArea, CheckLevel, DoctorReport, FlowScope, Hedy, NewAccount, NewProject,
    NewTemplate, PlanUsageState, Proposal, RECENT_HOURS, Setting, SkillFiles, TaskActivity,
    TemplateScope, UsageSummary,
};
use hedy_core::domain::PermissionMode;
use hedy_core::domain::memory::USER_AUTHOR;
use hedy_core::domain::permissions::BlockedFiles;
use hedy_core::domain::plan_usage::KeyCheck;
use hedy_core::domain::{
    Account, Category, ConfigFolder, Credentials, Ending, LoginState, Note, Phase, Project,
    PromptTemplate, Provider, Skill, SkillStatus, TaskState, UsageProblem, UsageSource,
    UsageWindow, WindowKind,
};
use hedy_core::i18n::{self, Language};
use hedy_core::tr;

use crate::cli::AddAccount;
use crate::mascot::{self, Mood};
use crate::spinner;
use crate::style::{Style, pad, tilde};

/// What to do when there are no accounts yet.
fn print_no_accounts(s: &Style) {
    let personal = tr!("Claude personal", "Personal Claude");
    let work = tr!("Claude trabajo", "Work Claude");
    let mut text = Vec::new();
    if s.enabled() {
        text.push(s.bold(tr!("¡Hola! Soy Hedy.", "Hi! I'm Hedy.")));
    }
    text.extend([
        tr!(
            "Todavía no hay cuentas. Agrega la primera, por ejemplo:",
            "No accounts yet. Add the first one, for example:"
        ),
        format!(
            "  {}",
            s.command(format!("hedy account add \"{personal}\" --claude"))
        ),
        format!(
            "  {}",
            s.command(format!(
                "hedy account add \"{work}\" --claude --default-folder"
            ))
        ),
    ]);
    mascot::print_beside(s, Mood::Hi, &text);
}

/// "Buenas tardes, Ana", from the time of day and `ui.name`.
fn greeting(hedy: &Hedy) -> String {
    let hello = match chrono::Local::now().hour() {
        6..12 => tr!("Buenos días", "Good morning"),
        12..20 => tr!("Buenas tardes", "Good afternoon"),
        _ => tr!("Buenas noches", "Good evening"),
    };
    let name = hedy
        .setting(Setting::UserName)
        .ok()
        .flatten()
        .filter(|n| !n.trim().is_empty());
    match name {
        Some(name) => tr!("¡{hello}, {name}!", "{hello}, {name}!"),
        None => tr!("¡{hello}!", "{hello}!"),
    }
}

/// Muted text whose `quoted` parts are painted as commands.
pub(crate) fn hint(s: &Style, text: &str) -> String {
    if !s.enabled() {
        return text.to_owned();
    }
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                s.command(part)
            } else {
                s.muted(part)
            }
        })
        .collect()
}

fn tips() -> Vec<String> {
    vec![
        tr!(
            "`hedy run` abre la CLI oficial con la cuenta de este proyecto.",
            "`hedy run` opens the official CLI with this project's account."
        ),
        tr!(
            "`hedy use <cuenta> --protect` reserva una cuenta solo para un proyecto.",
            "`hedy use <account> --protect` keeps an account for one project only."
        ),
        tr!(
            "`hedy tasks` muestra qué hacen tus IAs en todos los proyectos.",
            "`hedy tasks` shows what your AIs are doing in every project."
        ),
        tr!(
            "`hedy summary` muestra cuánto usaste, por cliente y por proyecto.",
            "`hedy summary` shows how much you used, by client and by project."
        ),
        tr!(
            "`hedy client <nombre>` agrupa el uso de tus proyectos por cliente.",
            "`hedy client <name>` groups your projects' usage by client."
        ),
        tr!(
            "`hedy memory` lista lo que tus IAs propusieron recordar; tú decides qué se guarda.",
            "`hedy memory` lists what your AIs proposed to remember; you decide what is kept."
        ),
        tr!(
            "`hedy config set ui.name <tu nombre>` y te saludo por tu nombre.",
            "`hedy config set ui.name <your name>` and I'll greet you by name."
        ),
        tr!(
            "`hedy config set ui.language en` me cambia a inglés.",
            "`hedy config set ui.language es` switches me to Spanish."
        ),
        tr!(
            "`hedy completions fish` activa el autocompletado (también bash y zsh).",
            "`hedy completions fish` turns on completions (bash and zsh too)."
        ),
        tr!(
            "`hedy doctor` revisa tus CLIs y cuentas, y avisa si una CLI cambió de versión.",
            "`hedy doctor` checks your CLIs and accounts, and warns when a CLI changed version."
        ),
        tr!(
            "`-C <carpeta>` usa cualquier comando sobre otro proyecto sin entrar en él.",
            "`-C <folder>` runs any command on another project without going there."
        ),
        tr!(
            "Si una cuenta llega a su límite te aviso: nunca cambio de cuenta sola.",
            "If an account hits its limit I'll tell you: I never switch accounts on my own."
        ),
    ]
}

/// One tip, different from run to run. Only in a terminal.
fn print_tip(s: &Style) {
    if !s.enabled() {
        return;
    }
    let tips = tips();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos() as usize);
    let tip = &tips[seed % tips.len()];
    println!("\n  {} {}\n", s.warn("✦"), hint(s, tip));
}

/// `hedy status --json`: the project, the default account and each account
/// with its login, as seen from `dir`. It starts only the login checks.
fn status_json(hedy: &Hedy, dir: &Path) -> Result<()> {
    let status = hedy.status(dir)?;
    let accounts: Vec<serde_json::Value> = status
        .accounts
        .iter()
        .map(|a| {
            let account = &a.account;
            let (login, plan) = match &a.login {
                LoginState::LoggedIn { plan } => ("loggedIn", plan.clone()),
                LoginState::LoggedOut => ("loggedOut", None),
                LoginState::Unknown => ("unknown", None),
            };
            serde_json::json!({
                "id": account.id.as_str(),
                "name": account.name,
                "provider": account.provider.as_str(),
                "kind": if account.is_subscription() { "subscription" } else { "apiKey" },
                "login": login,
                "plan": plan,
                "default": status.default_account.as_ref() == Some(&account.id),
                "available": a.available,
                "vpn": hedy.account_needs_vpn(account).unwrap_or(false),
                "projects": a.projects.iter().map(|p| p.path.display().to_string()).collect::<Vec<_>>(),
            })
        })
        .collect();
    let project = status.current_project.as_ref().map(|p| {
        serde_json::json!({
            "name": p.name,
            "path": p.path.display().to_string(),
            "account": p.account.as_ref().map(|a| a.as_str()),
            "protected": p.protected,
            "permissions": p.permission_mode.as_str(),
        })
    });
    let json = serde_json::json!({
        "project": project,
        "defaultAccount": status.default_account.as_ref().map(|a| a.as_str()),
        "accounts": accounts,
    });
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}

pub fn status(hedy: &Hedy, dir: &Path, json: bool) -> Result<()> {
    if json {
        return status_json(hedy, dir);
    }
    status_screen(hedy, dir, true).map(|_| ())
}

/// `hedy` alone: the status, then what to do next from here.
pub fn home(hedy: &Hedy, dir: &Path) -> Result<()> {
    // Without accounts, the screen already says how to add the first one.
    if !status_screen(hedy, dir, false)? {
        return Ok(());
    }
    let s = Style::for_stdout();
    crate::task::print_steps(&s, &home_steps(hedy, dir)?);
    if s.enabled() {
        println!();
    }
    Ok(())
}

/// What `hedy` suggests: making this folder a project; else answering or
/// reviewing its tasks, first the one that waits longest; else a new task.
fn home_steps(hedy: &Hedy, dir: &Path) -> Result<Vec<(String, String)>> {
    let Some(project) = hedy.project_for(dir)? else {
        return Ok(vec![
            (
                tr!("hedy use <cuenta>", "hedy use <account>"),
                tr!(
                    "hace de esta carpeta un proyecto, con esa cuenta",
                    "makes this folder a project, with that account"
                ),
            ),
            (
                tr!("hedy new <nombre>", "hedy new <name>"),
                tr!(
                    "empieza un proyecto desde cero",
                    "starts a project from scratch"
                ),
            ),
            (
                "hedy tasks --all".to_owned(),
                tr!(
                    "lo que hacen tus IAs en todos los proyectos",
                    "what your AIs are doing in every project"
                ),
            ),
        ]);
    };
    let mut steps = Vec::new();
    if project.account.is_none() && hedy.setting(Setting::DefaultAccount)?.is_none() {
        steps.push((
            tr!("hedy use <cuenta>", "hedy use <account>"),
            tr!(
                "elige con qué cuenta trabaja este proyecto",
                "picks the account this project works with"
            ),
        ));
    }
    let mut board = hedy.activity()?;
    board.retain(|a| a.task.project == project.path);
    let ids: Vec<&hedy_core::domain::TaskId> = board.iter().map(|a| &a.task.id).collect();
    let shorts = hedy.short_task_ids(&ids)?;
    let rows: Vec<_> = board.iter().zip(&shorts).collect();
    if let Some((item, short)) = rows.iter().find(|(a, _)| a.state.needs_you()) {
        let title = fit(&item.task.title, 40);
        let state = item.state.label();
        steps.push((
            format!("hedy task show {short}"),
            tr!(
                "«{title}» te espera: {state}",
                "«{title}» waits for you: {state}"
            ),
        ));
    }
    let ready = rows.iter().find(|(a, _)| {
        a.state == TaskState::Review
            && matches!(
                hedy.task_report(&a.task.id).ok().and_then(|r| r.ending),
                Some(Ending::Changes | Ending::Stopped { changes: true })
            )
    });
    if let Some((item, short)) = ready {
        let title = fit(&item.task.title, 40);
        steps.push((
            format!("hedy task diff {short}"),
            tr!(
                "«{title}» está lista: mira sus cambios",
                "«{title}» is ready: look at its changes"
            ),
        ));
        steps.push((
            format!("hedy task accept {short}"),
            tr!(
                "y llévalos a tu carpeta con un commit",
                "and bring them to your folder with a commit"
            ),
        ));
    }
    if steps.is_empty() {
        steps.push((
            tr!("hedy do \"…\"", "hedy do \"…\""),
            tr!(
                "pide un cambio a una IA y síguelo aquí",
                "ask an AI for a change and follow it here"
            ),
        ));
        steps.push((
            tr!("hedy ask \"…\"", "hedy ask \"…\""),
            tr!(
                "una pregunta rápida, sin tocar el código",
                "a quick question, without touching the code"
            ),
        ));
    }
    Ok(steps)
}

/// The status screen; `false` when there are no accounts yet (it says how to
/// add one). `tip`: one of Hedy's tips at the end, in a terminal.
fn status_screen(hedy: &Hedy, dir: &Path, tip: bool) -> Result<bool> {
    let s = Style::for_stdout();
    let ids: Vec<String> = hedy
        .accounts()?
        .into_iter()
        .map(|a| a.id.to_string())
        .collect();
    // Login checks and plan usage start processes: all of them in parallel.
    let (status, plans) = spinner::while_running(
        &tr!("Revisando tus cuentas…", "Checking your accounts…"),
        || {
            std::thread::scope(|scope| {
                let refreshes: Vec<_> = ids
                    .iter()
                    .map(|id| scope.spawn(move || hedy.refresh_plan_usage(id).ok()))
                    .collect();
                let status = hedy.status(dir);
                let plans: Vec<Option<PlanUsageState>> = refreshes
                    .into_iter()
                    .map(|h| h.join().ok().flatten())
                    .collect();
                (status, plans)
            })
        },
    );
    let status = status?;
    let plan_of = |id: &hedy_core::domain::AccountId| {
        ids.iter()
            .position(|i| i == id.as_str())
            .and_then(|i| plans[i].as_ref())
    };

    if status.accounts.is_empty() {
        print_no_accounts(&s);
        return Ok(false);
    }

    let find =
        |id: &hedy_core::domain::AccountId| status.accounts.iter().find(|a| &a.account.id == id);
    let mut text = Vec::new();
    if s.enabled() {
        text.extend([s.bold(greeting(hedy)), String::new()]);
    }
    match &status.current_project {
        Some(project) => {
            let lock = if project.protected {
                s.warn(tr!("  · protegido", "  · protected"))
            } else {
                String::new()
            };
            // The two titles are aligned.
            let titles = [tr!("Proyecto", "Project"), tr!("Cuenta", "Account")];
            let width = titles.iter().map(|t| t.chars().count()).max().unwrap_or(0);
            let [project_title, account_title] =
                titles.map(|t| pad(&s.muted(&t), t.chars().count(), width));
            text.push(format!(
                "{project_title} {}  {}{lock}",
                s.bold(&project.name),
                s.muted(short_path(&project.path)),
            ));
            let account = match project.account.as_ref().and_then(find) {
                Some(a) => account_label(&s, &a.account),
                None => hint(
                    &s,
                    &tr!(
                        "ninguna (usa `hedy use <cuenta>`)",
                        "none (use `hedy use <account>`)"
                    ),
                ),
            };
            text.push(format!("{account_title} {account}"));
        }
        None => {
            text.push(s.muted(tr!(
                "Esta carpeta no es un proyecto de Hedy.",
                "This folder is not a Hedy project."
            )));
            match status.default_account.as_ref().and_then(find) {
                Some(a) => text.push(format!(
                    "{}  {}",
                    s.muted(tr!("Cuenta por defecto", "Default account")),
                    account_label(&s, &a.account)
                )),
                None => text.push(hint(
                    &s,
                    &tr!(
                        "Sin cuenta por defecto (usa `hedy account default <cuenta>`).",
                        "No default account (use `hedy account default <account>`)."
                    ),
                )),
            }
        }
    }
    mascot::print_beside(&s, Mood::Hi, &text);

    println!("\n{}", s.section(&tr!("Cuentas", "Accounts")));
    let cards: Vec<Card> = status
        .accounts
        .iter()
        .map(|a| {
            let mut card = status_card(&s, a, status.default_account.as_ref());
            if let Some(plan) = plan_of(&a.account.id) {
                card.usage = plan_lines(&s, &a.account, plan);
            }
            card
        })
        .collect();
    print_cards(&s, &cards);
    if !tip {
        return Ok(true);
    }
    if s.enabled() {
        print_tip(&s);
    } else {
        println!(
            "\n{}",
            tr!(
                "Uso por proyecto y cliente: `hedy summary`.",
                "Usage by project and client: `hedy summary`."
            )
        );
    }
    Ok(true)
}

/// A mode in the words of `hedy permissions` (`manual`, `edits`, `auto`).
pub(crate) fn permission_mode(word: &str) -> PermissionMode {
    match word {
        "auto" => PermissionMode::Auto,
        "edits" => PermissionMode::AcceptEdits,
        _ => PermissionMode::Manual,
    }
}

/// What a permission mode lets through, for people.
pub(crate) fn permission_mode_text(mode: PermissionMode) -> String {
    match mode {
        PermissionMode::Manual => tr!(
            "manual: cada edición y cada comando piden permiso",
            "manual: every edit and command asks"
        ),
        PermissionMode::AcceptEdits => tr!(
            "aceptar ediciones: las ediciones van solas, los comandos preguntan",
            "accept edits: edits go through, commands ask"
        ),
        PermissionMode::Auto => tr!(
            "automático: ediciones y comandos van solos, salvo los arriesgados o los de fuera de la copia",
            "automatic: edits and commands go through, except risky ones or ones outside the copy"
        ),
    }
}

/// `hedy permissions`: what the current project's new tasks do without asking.
pub fn permissions(hedy: &Hedy, dir: &Path, mode: Option<&str>) -> Result<()> {
    let s = Style::for_stdout();
    let Some(mut project) = hedy.project_for(dir)? else {
        bail!(
            "{}",
            tr!(
                "esta carpeta no es un proyecto de Hedy; usa `hedy use <cuenta>` primero",
                "this folder is not a Hedy project; use `hedy use <account>` first"
            )
        );
    };
    if let Some(mode) = mode {
        let mode = permission_mode(mode);
        project = hedy.set_project_permission_mode(&project.path, mode)?;
    }
    let name = s.bold(&project.name);
    let what = permission_mode_text(project.permission_mode);
    println!(
        "{}",
        tr!(
            "Tareas nuevas de {name}: {what}",
            "New tasks of {name}: {what}"
        )
    );
    Ok(())
}

/// `hedy block`: the files the AI does not read in the current project.
pub fn block(
    hedy: &Hedy,
    dir: &Path,
    patterns: &[String],
    remove: bool,
    usual: bool,
    clear: bool,
) -> Result<()> {
    let s = Style::for_stdout();
    let Some(project) = hedy.project_for(dir)? else {
        bail!(
            "{}",
            tr!(
                "esta carpeta no es un proyecto de Hedy; usa `hedy use <cuenta>` primero",
                "this folder is not a Hedy project; use `hedy use <account>` first"
            )
        );
    };
    let current = project.blocked_files.patterns().to_vec();
    let changes = !patterns.is_empty() || usual || clear;
    let project = if changes {
        let named = BlockedFiles::new(patterns);
        let list: Vec<String> = if clear {
            Vec::new()
        } else if remove {
            current
                .into_iter()
                .filter(|p| !named.patterns().contains(p))
                .collect()
        } else {
            let usual = usual.then(BlockedFiles::suggested).unwrap_or_default();
            current
                .into_iter()
                .chain(named.patterns().iter().cloned())
                .chain(usual.patterns().iter().cloned())
                .collect()
        };
        hedy.set_project_blocked_files(&project.path, &list)?
    } else {
        project
    };
    let name = s.bold(&project.name);
    if project.blocked_files.is_empty() {
        println!(
            "{}",
            tr!(
                "La IA lee todos los archivos de {name}, también .env (como en Claude Code). Para guardar algunos: hedy block .env, o hedy block --usual.",
                "The AI reads every file in {name}, .env too (as in Claude Code). To keep some from it: hedy block .env, or hedy block --usual."
            )
        );
    } else {
        println!(
            "{}",
            tr!("La IA no lee en {name}:", "The AI does not read in {name}:")
        );
        for pattern in project.blocked_files.patterns() {
            println!("  {}", s.bold(pattern));
        }
    }
    Ok(())
}

pub fn set_client(hedy: &Hedy, dir: &Path, client: Option<&str>) -> Result<()> {
    let s = Style::for_stdout();
    let Some(project) = hedy.project_for(dir)? else {
        bail!(
            "{}",
            tr!(
                "esta carpeta no es un proyecto de Hedy; usa `hedy use <cuenta>` primero",
                "this folder is not a Hedy project; use `hedy use <account>` first"
            )
        );
    };
    let project = hedy.set_project_client(&project.path, client)?;
    let name = s.bold(&project.name);
    match &project.client {
        Some(client) => {
            let client = s.bold(client);
            println!(
                "{} {}",
                s.ok("✔"),
                tr!("{name} es para {client}", "{name} is for {client}")
            );
        }
        None => println!(
            "{}",
            tr!(
                "{name} ya no tiene cliente",
                "{name} no longer has a client"
            )
        ),
    }
    Ok(())
}

/// Spanish writes decimals with a comma.
fn decimals(number: String) -> String {
    match i18n::language() {
        Language::Spanish => number.replace('.', ","),
        Language::English => number,
    }
}

/// "182 k" / "1,2 M" tokens.
pub(crate) fn tokens(n: u64) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{} k", n / 1_000),
        _ => decimals(format!("{:.1} M", n as f64 / 1_000_000.0)),
    }
}

pub(crate) fn usd(cost: Option<f64>) -> String {
    cost.map_or_else(|| "—".into(), |c| decimals(format!("${c:.2}")))
}

/// `~/…` path, keeping its end when it is long.
pub(crate) fn short_path(path: &Path) -> String {
    const MAX: usize = 40;
    let path = tilde(path);
    let len = path.chars().count();
    if len <= MAX {
        return path;
    }
    let tail: String = path.chars().skip(len - (MAX - 1)).collect();
    format!("…{tail}")
}

/// Cuts `text` to `width` characters with an ellipsis.
fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        text.to_owned()
    } else {
        let cut: String = text.chars().take(width.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

/// Splits `text` into lines of at most `width` characters.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("never empty");
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines
}

const NAME_WIDTH: usize = 24;
const BAR_WIDTH: usize = 20;

pub fn summary(hedy: &Hedy, days: u32) -> Result<()> {
    let s = Style::for_stdout();
    let summary = hedy.usage_summary(days)?;
    let period = if days == 7 {
        tr!("esta semana", "this week")
    } else {
        tr!("los últimos {days} días", "in the last {days} days")
    };
    if summary.projects.is_empty() {
        let mut text = vec![tr!(
            "Sin uso registrado {period}.",
            "No usage recorded {period}."
        )];
        if s.enabled() {
            text.push(s.muted(tr!(
                "Lo que hagas con Hedy aparecerá aquí, por cliente y por proyecto.",
                "What you do with Hedy will show up here, by client and by project."
            )));
        }
        mascot::print_beside(&s, Mood::Sleepy, &text);
        return Ok(());
    }

    println!();
    for line in summary_report(&s, &summary, &period) {
        println!("{line}");
    }
    println!();
    Ok(())
}

/// The lines of `hedy summary` when something was used. Tokens for every
/// account; a cost column only when an API key spent something, since that is
/// the only usage really paid (a subscription's cost is the CLI's guess). The
/// per-client table only when some project has a client.
fn summary_report(s: &Style, summary: &UsageSummary, period: &str) -> Vec<String> {
    let mut total = hedy_core::domain::UsageSample::default();
    for p in &summary.projects {
        total.add(&p.usage);
    }
    let paid = total.cost_usd.is_some();
    let mut totals = format!("{} tokens", tokens(total.total_tokens()));
    if paid {
        let cost = usd(total.cost_usd);
        totals.push_str(&tr!(
            " · {cost} de costo estimado (API key)",
            " · {cost} estimated cost (API key)"
        ));
    }
    let mut lines = vec![format!(
        "  {}  {}",
        s.bold(tr!("Uso {period}", "Usage {period}")),
        s.accent(totals)
    )];

    let mut table = |title: String, rows: Vec<(String, u64, Option<f64>)>| {
        lines.push(String::new());
        lines.push(s.section(&title));
        let max = rows.iter().map(|r| r.1).max().unwrap_or(0).max(1);
        for (name, used, cost) in rows {
            let name = fit(&name, NAME_WIDTH);
            let bar = if s.enabled() {
                format!("{}  ", s.bar(used as f64 / max as f64, BAR_WIDTH))
            } else {
                String::new()
            };
            let cost = if paid {
                format!("  {}", s.muted(format!("{:>8}", usd(cost))))
            } else {
                String::new()
            };
            lines.push(format!(
                "  {}  {bar}{:>8}{cost}",
                pad(&name, name.chars().count(), NAME_WIDTH),
                tokens(used),
            ));
        }
    };
    let grouped = summary.clients.iter().any(|c| c.client.is_some());
    if grouped {
        let no_client = tr!("Sin cliente", "No client");
        table(
            tr!("Por cliente", "By client"),
            summary
                .clients
                .iter()
                .map(|c| {
                    let name = c.client.clone().unwrap_or_else(|| no_client.clone());
                    (name, c.usage.total_tokens(), c.usage.cost_usd)
                })
                .collect(),
        );
    }
    table(
        tr!("Por proyecto", "By project"),
        summary
            .projects
            .iter()
            .map(|p| (p.name.clone(), p.usage.total_tokens(), p.usage.cost_usd))
            .collect(),
    );

    let mut note = tr!(
        "Tokens que Hedy registró en sus tareas.",
        "Tokens Hedy recorded in its tasks."
    );
    if paid {
        note.push(' ');
        note.push_str(&tr!(
            "El costo es una estimación y solo cuenta las cuentas con API key, según el precio de `api_price.<proveedor>`.",
            "The cost is an estimate and only counts API-key accounts, from the `api_price.<provider>` price."
        ));
    }
    if !grouped {
        note.push(' ');
        note.push_str(&tr!(
            "Para agrupar proyectos por cliente: `hedy client <nombre>`.",
            "To group projects by client: `hedy client <name>`."
        ));
    }
    lines.push(String::new());
    lines.extend(
        wrap(&note, 72)
            .iter()
            .map(|line| format!("  {}", hint(s, line))),
    );
    lines
}

/// "3 min", "2 h 5 min", "3 d".
fn duration(seconds: i64) -> String {
    let seconds = seconds.max(0);
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3_600 => format!("{} min", seconds / 60),
        3_600..86_400 => match (seconds % 3_600) / 60 {
            0 => format!("{} h", seconds / 3_600),
            minutes => format!("{} h {minutes} min", seconds / 3_600),
        },
        _ => format!("{} d", seconds / 86_400),
    }
}

fn phase_label(phase: Phase) -> String {
    match phase {
        Phase::Plan => tr!("plan", "plan"),
        Phase::Implement => tr!("implementación", "implementation"),
        Phase::Tests => tr!("tests", "tests"),
        Phase::Review => tr!("revisión", "review"),
    }
}

/// The mark and the colored label of a task's state.
fn state_mark(s: &Style, state: TaskState) -> (String, String) {
    let label = state.label();
    match state {
        TaskState::Plan | TaskState::Permission => (s.warn("◆"), s.warn(label)),
        TaskState::Limited => (s.warn("■"), s.warn(label)),
        TaskState::Working => (s.accent("▶"), s.accent(label)),
        TaskState::Review | TaskState::Answered => (s.ok("✔"), s.ok(label)),
        TaskState::Failed => (s.error("✗"), s.error(label)),
        TaskState::Accepted | TaskState::Cancelled => (s.muted("·"), s.muted(label)),
    }
}

fn ending_mark(s: &Style, ending: Ending) -> (String, String) {
    let label = ending.label();
    match ending {
        Ending::Changes => (s.ok("✔"), s.ok(label)),
        Ending::Unchanged => (s.muted("·"), s.muted(label)),
        Ending::Stopped { .. } => (s.warn("■"), s.warn(label)),
    }
}

const TASK_TITLE_WIDTH: usize = 46;

/// What `hedy tasks` shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct TasksOptions<'a> {
    pub json: bool,
    /// Only this project (its name or folder).
    pub project: Option<&'a str>,
    /// Every project, even inside one.
    pub all: bool,
}

pub(crate) fn ending_key(ending: Ending) -> &'static str {
    match ending {
        Ending::Changes => "changes",
        Ending::Unchanged => "unchanged",
        Ending::Stopped { .. } => "stopped",
    }
}

/// The project `--project` names: its name, or a folder in it.
fn named_project(hedy: &Hedy, dir: &Path, name: &str) -> Result<Project> {
    if let Some(project) = hedy.projects()?.into_iter().find(|p| p.name == name) {
        return Ok(project);
    }
    match hedy.project_for(&dir.join(name)).ok().flatten() {
        Some(project) => Ok(project),
        None => bail!(
            "{}",
            tr!(
                "no hay un proyecto «{name}»: usa su nombre (mira `hedy status`) o su carpeta",
                "there is no project «{name}»: use its name (see `hedy status`) or its folder"
            )
        ),
    }
}

/// `hedy tasks`: what the AIs are doing, what needs the user first, each
/// task with its short id. Inside a project, only its tasks (unless `--all`).
pub fn tasks(hedy: &Hedy, dir: &Path, options: TasksOptions) -> Result<()> {
    let s = Style::for_stdout();
    // Runs of a trial whose `hedy skills try` was killed are not shown as
    // waiting forever.
    hedy.tidy_orphan_trials();
    let mut board = hedy.activity()?;
    let scope = match (options.all, options.project) {
        (true, _) => None,
        (false, Some(name)) => Some(named_project(hedy, dir, name)?.path),
        (false, None) => hedy.project_for(dir).ok().flatten().map(|p| p.path),
    };
    let elsewhere = |board: &[TaskActivity], needing: bool| {
        scope.as_ref().map_or(0, |path| {
            board
                .iter()
                .filter(|a| a.task.project != *path && (!needing || a.state.needs_you()))
                .count()
        })
    };
    let (others, others_need_you) = (elsewhere(&board, false), elsewhere(&board, true));
    if let Some(path) = &scope {
        board.retain(|a| a.task.project == *path);
    }
    let ids: Vec<&hedy_core::domain::TaskId> = board.iter().map(|a| &a.task.id).collect();
    let shorts = hedy.short_task_ids(&ids)?;
    // A task in review says how it got there: changes, none, or stopped.
    let endings: Vec<Option<Ending>> = board
        .iter()
        .map(|item| {
            (item.state == TaskState::Review)
                .then(|| hedy.task_report(&item.task.id).ok()?.ending)
                .flatten()
        })
        .collect();

    if options.json {
        let items: Vec<serde_json::Value> = board
            .iter()
            .zip(&shorts)
            .zip(&endings)
            .map(|((item, short), ending)| {
                serde_json::json!({
                    "id": item.task.id.as_str(),
                    "short": short,
                    "title": item.task.title,
                    "project": item.task.project.display().to_string(),
                    "project_name": item.project_name,
                    "state": item.state,
                    "status": item.task.status,
                    "ending": ending.map(ending_key),
                    "needs_you": item.state.needs_you(),
                    "mode": item.task.mode,
                    "account": item.task.account.as_str(),
                    "model": item.task.model,
                    "agent": item.agent,
                    "branch": item.task.workspace.as_ref().map(|w| w.branch.clone()),
                    "created_at": item.task.created_at,
                    "updated_at": item.updated_at,
                })
            })
            .collect();
        println!(
            "{}",
            crate::team::safe_json(&serde_json::Value::Array(items))?
        );
        return Ok(());
    }

    if board.is_empty() {
        let mut text = vec![if scope.is_some() {
            tr!(
                "No hay tareas de este proyecto en curso ni de las últimas {RECENT_HOURS} h.",
                "No tasks of this project running, and none in the last {RECENT_HOURS} h."
            )
        } else {
            tr!(
                "No hay tareas en curso ni de las últimas {RECENT_HOURS} h.",
                "No running tasks, and none in the last {RECENT_HOURS} h."
            )
        }];
        if others > 0 {
            text.push(hint(
                &s,
                &tr!(
                    "Otros proyectos tienen {others}: `hedy tasks --all`.",
                    "Other projects have {others}: `hedy tasks --all`."
                ),
            ));
        } else if s.enabled() {
            text.push(s.muted(tr!(
                "Pídele algo a una IA con `hedy do \"…\"` o desde la app de Hedy y aparecerá aquí.",
                "Ask an AI for something with `hedy do \"…\"` or in the Hedy app and it will show up here."
            )));
        }
        mascot::print_beside(&s, Mood::Sleepy, &text);
        return Ok(());
    }

    let accounts = hedy.accounts()?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let rows: Vec<(&TaskActivity, &String, Option<Ending>)> = board
        .iter()
        .zip(&shorts)
        .zip(endings.iter().copied())
        .map(|((item, short), ending)| (item, short, ending))
        .collect();
    let needs_you: Vec<_> = rows.iter().filter(|r| r.0.state.needs_you()).collect();
    let working: Vec<_> = rows
        .iter()
        .filter(|r| r.0.state == TaskState::Working)
        .collect();
    let recent: Vec<_> = rows.iter().filter(|r| !r.0.state.is_active()).collect();
    let widest_short = shorts.iter().map(|s| s.chars().count()).max().unwrap_or(0);

    let row = |(item, short, ending): &(&TaskActivity, &String, Option<Ending>)| {
        let (mark, label) = match ending {
            Some(ending) => ending_mark(&s, *ending),
            None => state_mark(&s, item.state),
        };
        let title = fit(&item.task.title, TASK_TITLE_WIDTH);
        let title_len = title.chars().count();
        println!(
            "  {mark} {}  {}  {label}",
            pad(&s.command(short), short.chars().count(), widest_short),
            pad(&s.bold(title), title_len, TASK_TITLE_WIDTH)
        );
        let account = accounts.iter().find(|a| a.id == item.task.account);
        let who = match account {
            Some(a) => format!("{} {}", s.chip(a.color), a.name),
            None => item.task.account.to_string(),
        };
        let time = if item.state.is_active() {
            let elapsed = duration(now - item.task.created_at);
            tr!("{elapsed} en marcha", "running for {elapsed}")
        } else {
            let ago = duration(now - item.updated_at);
            tr!("hace {ago}", "{ago} ago")
        };
        let details = [
            s.muted(&item.project_name),
            who,
            s.muted(&item.agent),
            s.muted(phase_label(item.phase)),
            s.muted(time),
        ];
        println!(
            "  {}{}",
            " ".repeat(widest_short + 3),
            details.join(&s.muted(" · "))
        );
        if s.enabled() {
            println!();
        }
    };

    for (title, items) in [
        (tr!("Te necesitan", "Need you"), &needs_you),
        (tr!("En curso", "Running"), &working),
        (
            tr!("Últimas {RECENT_HOURS} h", "Last {RECENT_HOURS} h"),
            &recent,
        ),
    ] {
        if items.is_empty() {
            continue;
        }
        println!("\n{}", s.section(&format!("{title} ({})", items.len())));
        if s.enabled() {
            println!();
        }
        for item in items.iter() {
            row(item);
        }
    }
    let mut hints = Vec::new();
    if let Some(first) = needs_you.first() {
        let short = first.1;
        hints.push(tr!(
            "Respóndeles en la app de Hedy (ahí están el plan, el permiso o el límite), o detén una con `hedy task stop {short}`.",
            "Answer them in the Hedy app (the plan, the permission or the limit is there), or stop one with `hedy task stop {short}`."
        ));
    }
    if let Some(first) = recent.iter().find(|r| {
        matches!(
            r.2,
            Some(Ending::Changes) | Some(Ending::Stopped { changes: true })
        )
    }) {
        let short = first.1;
        hints.push(tr!(
            "Revisa una con `hedy task show {short}`, `hedy task diff {short}` o `hedy task accept {short}`.",
            "Review one with `hedy task show {short}`, `hedy task diff {short}` or `hedy task accept {short}`."
        ));
    }
    if others_need_you > 0 {
        hints.push(tr!(
            "{others_need_you} de otros proyectos te necesitan: `hedy tasks --all`.",
            "{others_need_you} in other projects need you: `hedy tasks --all`."
        ));
    }
    for text in &hints {
        println!("  {} {}", s.accent("→"), hint(&s, text));
    }
    if !hints.is_empty() && s.enabled() {
        println!();
    }
    Ok(())
}

fn account_label(s: &Style, account: &Account) -> String {
    format!(
        "{} {} {}",
        s.chip(account.color),
        s.bold(&account.name),
        s.muted(format!("({})", account.id))
    )
}

fn kind_label(account: &Account) -> String {
    let kind = match &account.credentials {
        Credentials::ApiKey => "API key".to_owned(),
        Credentials::Subscription(ConfigFolder::Default) => tr!(
            "suscripción · carpeta por defecto",
            "subscription · default folder"
        ),
        Credentials::Subscription(ConfigFolder::Managed(_)) => {
            tr!("suscripción", "subscription")
        }
    };
    format!("{} · {kind}", account.provider)
}

fn login_label(s: &Style, account: &Account, login: &LoginState) -> String {
    let text = match (login, account.is_subscription()) {
        (LoginState::LoggedIn { plan: Some(plan) }, _) => {
            tr!("✔ conectada · {plan}", "✔ signed in · {plan}")
        }
        (LoginState::LoggedIn { plan: None }, true) => tr!("✔ conectada", "✔ signed in"),
        (LoginState::LoggedIn { plan: None }, false) => tr!("✔ key guardada", "✔ key saved"),
        (LoginState::LoggedOut, true) => tr!("✗ sin sesión", "✗ signed out"),
        (LoginState::LoggedOut, false) => tr!("✗ sin key", "✗ no key"),
        (LoginState::Unknown, _) => tr!("? desconocido", "? unknown"),
    };
    match login {
        LoginState::LoggedIn { .. } => s.ok(&text),
        LoginState::LoggedOut => s.error(&text),
        LoginState::Unknown => s.warn(&text),
    }
}

/// An account in two lines: name and login on the first, details below.
struct Card {
    account: Account,
    dimmed: bool,
    login: Option<String>,
    details: Vec<String>,
    projects: Option<String>,
    /// Plan usage: one line per window, then where it came from.
    usage: Vec<String>,
    /// A command that fixes something, shown with an arrow.
    fix: Option<String>,
}

/// "Sesión (5 h)", "Esta semana", "Hoy", "60 min".
fn window_label(w: &UsageWindow) -> String {
    match w.kind {
        WindowKind::Session => tr!("Sesión (5 h)", "Session (5 h)"),
        WindowKind::Week => tr!("Esta semana", "This week"),
        WindowKind::Day => tr!("Hoy", "Today"),
        WindowKind::Other => match w.minutes {
            Some(m) if m >= 60 && m % 60 == 0 => format!("{} h", m / 60),
            Some(m) => format!("{m} min"),
            None => tr!("Otro límite", "Other limit"),
        },
    }
}

/// When a window renews, in local time: "hoy 19:00", "mañana 00:00",
/// "20/11 00:00"; the source's own text when the time is unknown.
fn reset_label(w: &UsageWindow) -> Option<String> {
    use chrono::TimeZone;
    let Some(at) = w
        .resets_at
        .and_then(|t| chrono::Local.timestamp_opt(t, 0).single())
    else {
        return w
            .resets_text
            .clone()
            .map(|text| tr!("se renueva {text}", "renews {text}"));
    };
    let time = at.format("%H:%M");
    let days = (at.date_naive() - chrono::Local::now().date_naive()).num_days();
    let when = match days {
        0 => tr!("hoy {time}", "today {time}"),
        1 => tr!("mañana {time}", "tomorrow {time}"),
        _ => at.format("%d/%m %H:%M").to_string(),
    };
    Some(tr!("se renueva {when}", "renews {when}"))
}

/// "hace 2 min", "just now".
pub(crate) fn age_label(secs: i64) -> String {
    match secs.max(0) {
        s if s < 60 => tr!("hace un momento", "just now"),
        s if s < 3600 => {
            let m = s / 60;
            tr!("hace {m} min", "{m} min ago")
        }
        s if s < 86_400 => {
            let h = s / 3600;
            tr!("hace {h} h", "{h} h ago")
        }
        s => {
            let d = s / 86_400;
            tr!("hace {d} d", "{d} d ago")
        }
    }
}

/// The plan's windows as bars, the per-model windows in one line, and a muted
/// note with the source and its age. Thresholds as in the app: 80 % warns,
/// 95 % is an error.
fn plan_lines(s: &Style, account: &Account, plan: &PlanUsageState) -> Vec<String> {
    let provider = account.provider.display_name();
    if !plan.supported {
        return if account.is_subscription() {
            vec![s.muted(tr!(
                "{provider} aún no informa el límite del plan a Hedy",
                "{provider} does not report its plan limit to Hedy yet"
            ))]
        } else {
            Vec::new()
        };
    }
    let failed = match plan.problem {
        Some(UsageProblem::SpendsTokens) => Some(tr!(
            "esta versión gastaría tokens para leerlo; Hedy no lo pregunta",
            "this version would spend tokens to read it; Hedy does not ask"
        )),
        Some(UsageProblem::Unavailable) => {
            Some(tr!("no se pudo leer ahora", "could not be read now"))
        }
        _ => None,
    };
    let Some(usage) = &plan.usage else {
        let reason = failed.unwrap_or_else(|| tr!("sin datos aún", "no data yet"));
        return vec![s.muted(tr!("Límite del plan: {reason}", "Plan limit: {reason}"))];
    };
    let mut lines = Vec::new();
    let shared: Vec<&UsageWindow> = usage.windows.iter().filter(|w| w.model.is_none()).collect();
    let width = shared
        .iter()
        .map(|w| window_label(w).chars().count())
        .max()
        .unwrap_or(0);
    for w in &shared {
        let label = window_label(w);
        let percent = format!("{:>3.0}%", w.percent);
        let percent = if w.percent >= 95.0 {
            s.error(percent)
        } else if w.percent >= 80.0 {
            s.warn(percent)
        } else {
            percent
        };
        let mut line = format!(
            "{} {} {percent}",
            pad(&label, label.chars().count(), width),
            s.bar(w.percent / 100.0, 10),
        );
        if let Some(reset) = reset_label(w) {
            line.push_str(&format!("  {}", s.muted(reset)));
        }
        lines.push(line);
    }
    let models: Vec<String> = usage
        .model_windows()
        .filter(|w| w.percent > 0.0)
        .map(|w| {
            format!(
                "{} {:.0}%",
                w.model.as_deref().unwrap_or_default(),
                w.percent
            )
        })
        .collect();
    if !models.is_empty() {
        let list = models.join(" · ");
        lines.push(s.muted(tr!("por modelo: {list}", "per model: {list}")));
    }
    if let Some(balance) = &usage.balance {
        let amount = format!("{:.2} {}", balance.available, balance.currency);
        lines.push(tr!("Saldo {amount}", "Balance {amount}"));
    }
    let source = match usage.source {
        UsageSource::ClaudeUsage => tr!("según /usage de Claude Code", "from Claude Code's /usage"),
        UsageSource::CodexRateLimits => tr!("según Codex", "from Codex"),
        UsageSource::TaskReport => tr!("según una tarea de Hedy", "from a Hedy task"),
        UsageSource::MoonshotBalance => tr!("según Moonshot", "from Moonshot"),
        UsageSource::DeepSeekBalance => tr!("según DeepSeek", "from DeepSeek"),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let mut note = format!("{source} · {}", age_label(now - usage.checked_at));
    if let Some(failed) = failed {
        note.push_str(&format!(" · {failed}"));
    }
    lines.push(s.muted(note));
    lines
}

fn print_cards(s: &Style, cards: &[Card]) {
    let head_len = |c: &Card| c.account.name.chars().count() + 1 + c.account.id.as_str().len();
    let width = cards.iter().map(head_len).max().unwrap_or(0);
    for card in cards {
        let a = &card.account;
        let name = if card.dimmed {
            s.muted(&a.name)
        } else {
            s.bold(&a.name)
        };
        let head = format!("{name} {}", s.muted(a.id.as_str()));
        match &card.login {
            Some(login) => println!(
                "  {} {}   {login}",
                s.chip(a.color),
                pad(&head, head_len(card), width)
            ),
            None => println!("  {} {head}", s.chip(a.color)),
        }
        println!("    {}", s.muted(card.details.join(" · ")));
        for line in &card.usage {
            println!("    {line}");
        }
        if let Some(projects) = &card.projects {
            println!("    {}", s.muted(projects));
        }
        if let Some(fix) = &card.fix {
            println!("    {} {}", s.accent("→"), s.command(fix));
        }
        if s.enabled() {
            println!();
        }
    }
}

fn status_card(
    s: &Style,
    status: &AccountStatus,
    default: Option<&hedy_core::domain::AccountId>,
) -> Card {
    let a = &status.account;
    let mut details = vec![kind_label(a)];
    if default == Some(&a.id) {
        details.push(tr!("cuenta por defecto", "default account"));
    }
    if !status.available {
        details.push(tr!("no disponible aquí", "not available here"));
    }
    let projects: Vec<String> = status
        .projects
        .iter()
        .map(|p| {
            if p.protected {
                let name = &p.name;
                tr!("{name} (protegido)", "{name} (protected)")
            } else {
                p.name.clone()
            }
        })
        .collect();
    let projects = (!projects.is_empty()).then(|| {
        let list = projects.join(", ");
        tr!("proyectos: {list}", "projects: {list}")
    });
    let fix = matches!(status.login, LoginState::LoggedOut)
        .then(|| format!("hedy account login {}", a.id));
    Card {
        account: a.clone(),
        dimmed: !status.available,
        login: Some(login_label(s, a, &status.login)),
        details,
        projects,
        usage: Vec::new(),
        fix,
    }
}

pub fn list_accounts(hedy: &Hedy) -> Result<()> {
    let s = Style::for_stdout();
    let accounts = hedy.accounts()?;
    if accounts.is_empty() {
        print_no_accounts(&s);
        return Ok(());
    }
    let default = hedy.setting(Setting::DefaultAccount)?;
    let cards: Vec<Card> = accounts
        .into_iter()
        .map(|a| {
            let mut details = vec![kind_label(&a)];
            match &a.credentials {
                Credentials::Subscription(ConfigFolder::Managed(p)) => details.push(tilde(p)),
                // The kind already says "default folder".
                Credentials::Subscription(ConfigFolder::Default) => {}
                Credentials::ApiKey => {
                    details.push(tr!("llavero del sistema", "system keyring"));
                    if let Ok(Some(url)) = hedy.own_api_url(&a) {
                        details.push(url);
                    }
                }
            }
            if default.as_deref() == Some(a.id.as_str()) {
                details.push(tr!("cuenta por defecto", "default account"));
            }
            if hedy.account_needs_vpn(&a).unwrap_or(false) {
                details.push(tr!("solo con VPN", "VPN only"));
            }
            Card {
                account: a,
                dimmed: false,
                login: None,
                details,
                projects: None,
                usage: Vec::new(),
                fix: None,
            }
        })
        .collect();
    if s.enabled() {
        println!();
    }
    print_cards(&s, &cards);
    Ok(())
}

pub fn add_account(hedy: &Hedy, args: AddAccount) -> Result<()> {
    let s = Style::for_stdout();
    let provider = args.provider();
    let api_key = args.api.is_some();
    let account = hedy.add_account(NewAccount {
        name: args.name,
        provider,
        api_key,
        default_folder: args.default_folder,
        color: args.color,
    })?;
    let (label, kind) = (account_label(&s, &account), kind_label(&account));
    let mut text = vec![
        s.ok(tr!("✔ Cuenta creada", "✔ Account created")),
        format!("{label} {}", s.muted(format!("· {kind}"))),
    ];
    if hedy.setting(Setting::DefaultAccount)?.is_none() {
        hedy.set_setting(Setting::DefaultAccount, Some(account.id.as_str()))?;
        text.push(s.muted(tr!(
            "Es la cuenta por defecto para los proyectos sin cuenta.",
            "It is the default account for projects without one."
        )));
    }
    mascot::print_beside(&s, Mood::Happy, &text);
    if let Some(url) = &args.api_url {
        hedy.set_account_api_url(account.id.as_str(), Some(url))?;
    }
    if provider == Provider::Gemini && !api_key {
        println!(
            "{}",
            s.warn(tr!(
                "Aviso: Gemini CLI ya no acepta cuentas personales de Google (solo Code Assist Standard/Enterprise). Para una cuenta personal usa `--antigravity` o `--api gemini`.",
                "Warning: Gemini CLI no longer accepts personal Google accounts (only Code Assist Standard/Enterprise). For a personal account use `--antigravity` or `--api gemini`."
            ))
        );
    }
    if !args.no_login {
        login(hedy, account.id.as_str())?;
    }
    Ok(())
}

pub fn login(hedy: &Hedy, id: &str) -> Result<()> {
    let s = Style::for_stdout();
    let account = hedy.account(id)?;

    if !account.is_subscription() {
        let key = read_api_key(&account)?;
        hedy.set_api_key(id, &key)?;
        println!(
            "{}",
            s.ok(tr!(
                "✔ API key guardada en el llavero del sistema.",
                "✔ API key saved in the system keyring."
            ))
        );
        print_key_check(&s, &account, &hedy.check_api_key(id)?);
        return Ok(());
    }
    if let LoginState::LoggedIn { plan } = hedy.login_state(&account)? {
        let plan = plan.map(|p| format!(" ({p})")).unwrap_or_default();
        let name = &account.name;
        println!(
            "{}",
            s.ok(tr!(
                "✔ {name} ya tiene sesión iniciada{plan}.",
                "✔ {name} is already signed in{plan}."
            ))
        );
        return Ok(());
    }
    println!("{}", s.muted(login_hint(account.provider)));
    let code = hedy.login(id)?;
    if code != Some(0) {
        bail!(
            "{}",
            tr!(
                "el login terminó con error (código {code:?})",
                "the login ended with an error (code {code:?})"
            )
        );
    }
    let name = &account.name;
    match hedy.login_state(&account)? {
        LoginState::LoggedOut => bail!(
            "{}",
            tr!(
                "la cuenta sigue sin sesión",
                "the account is still signed out"
            )
        ),
        _ => mascot::print_beside(
            &s,
            Mood::Happy,
            &[s.ok(tr!("✔ {name} lista.", "✔ {name} is ready."))],
        ),
    }
    Ok(())
}

/// What the user does in the official login of each CLI.
fn login_hint(provider: Provider) -> String {
    match provider {
        Provider::Gemini => tr!(
            "Gemini pide el login al abrirse: elige «Log in with Google» y sal con /quit.",
            "Gemini asks you to log in when it opens: choose \"Log in with Google\" and exit with /quit."
        ),
        Provider::Kimi => tr!(
            "Kimi Code se abre: escribe /login, elige «Kimi Code (OAuth)» y sal con /exit.",
            "Kimi Code opens: type /login, choose \"Kimi Code (OAuth)\" and exit with /exit."
        ),
        Provider::Antigravity => tr!(
            "Antigravity abre el login de Google: inicia sesión y pega el código que te muestra.",
            "Antigravity opens the Google login: sign in and paste the code it shows you."
        ),
        _ => tr!("Abriendo el login oficial…", "Opening the official login…"),
    }
}

/// What the free test call said about a key just saved.
fn print_key_check(s: &Style, account: &Account, check: &KeyCheck) {
    let provider = account.provider.display_name();
    let line = match check {
        KeyCheck::Works { balance: Some(b) } => {
            let amount = format!("{:.2} {}", b.available, b.currency);
            s.ok(tr!(
                "✔ {provider} acepta la key · saldo {amount}",
                "✔ {provider} accepts the key · balance {amount}"
            ))
        }
        KeyCheck::Works { balance: None } => s.ok(tr!(
            "✔ {provider} acepta la key.",
            "✔ {provider} accepts the key."
        )),
        KeyCheck::Rejected { status } => {
            let id = &account.id;
            s.warn(tr!(
                "{provider} rechazó la key (HTTP {status}). Revisa que esté entera y sea de esta dirección; se cambia con `hedy account url {id}`.",
                "{provider} rejected the key (HTTP {status}). Check that it is complete and belongs to this address; change it with `hedy account url {id}`."
            ))
        }
        KeyCheck::Unknown { detail } => s.muted(tr!(
            "No se pudo comprobar la key ({detail}); se probará en la primera tarea.",
            "Could not check the key ({detail}); the first task will try it."
        )),
    };
    println!("{line}");
}

/// `hedy account vpn <id> [on|off]`: sets it, then says how things stand.
pub fn account_vpn(hedy: &Hedy, id: &str, state: Option<&str>) -> Result<()> {
    let s = Style::for_stdout();
    let account = match state {
        Some(state) => hedy.set_account_vpn(id, state == "on")?,
        None => hedy.account(id)?,
    };
    let label = account_label(&s, &account);
    let vpn = hedy.vpn_state();
    let interface = vpn.interface.clone().unwrap_or_default();
    if hedy.account_needs_vpn(&account)? {
        println!(
            "{} {}",
            s.ok("✔"),
            tr!(
                "{label} trabaja solo con VPN.",
                "{label} only works with a VPN."
            )
        );
        let now = if vpn.active {
            s.ok(tr!("VPN activa · {interface}", "VPN on · {interface}"))
        } else if vpn.interface.is_some() {
            s.warn(tr!(
                "Sin VPN ahora (sale por {interface}): esta cuenta no trabajará hasta que la actives.",
                "No VPN now (traffic leaves by {interface}): this account will not work until you turn it on."
            ))
        } else {
            s.warn(tr!(
                "Sin VPN ni conexión ahora: esta cuenta no trabajará hasta que actives la VPN.",
                "No VPN or connection now: this account will not work until you turn the VPN on."
            ))
        };
        println!("  {now}");
    } else {
        println!(
            "{} {}",
            s.ok("✔"),
            tr!(
                "{label} trabaja con o sin VPN.",
                "{label} works with or without a VPN."
            )
        );
    }
    Ok(())
}

pub fn set_account_url(hedy: &Hedy, id: &str, url: Option<&str>) -> Result<()> {
    let s = Style::for_stdout();
    let account = hedy.set_account_api_url(id, url)?;
    let label = account_label(&s, &account);
    let now = hedy.api_url_of(&account)?;
    println!(
        "{} {}",
        s.ok("✔"),
        tr!("{label} llama a {now}", "{label} calls {now}")
    );
    Ok(())
}

fn read_api_key(account: &Account) -> Result<String> {
    if std::io::stdin().is_terminal() {
        let name = &account.name;
        Ok(rpassword::prompt_password(tr!(
            "API key de {name} (no se muestra): ",
            "API key for {name} (hidden): "
        ))?)
    } else {
        let mut line = String::new();
        std::io::stdin().lock().read_line(&mut line)?;
        Ok(line)
    }
}

pub fn remove_account(hedy: &Hedy, id: &str, reassign: Option<&str>) -> Result<()> {
    let s = Style::for_stdout();
    if let Some(other) = reassign {
        let target = hedy.account(other)?;
        let label = account_label(&s, &target);
        for project in hedy.reassign_account(id, other)? {
            let name = s.bold(&project.name);
            let path = s.muted(short_path(&project.path));
            println!(
                "{} {}",
                s.ok("✔"),
                tr!(
                    "{name} {path} pasa a {label}",
                    "{name} {path} moves to {label}"
                )
            );
        }
    }
    let account = match hedy.remove_account(id) {
        Err(error @ hedy_core::application::AppError::AccountInUse { .. }) => {
            bail!(
                "{error}\n  {}",
                tr!(
                    "o pásalos a otra al quitarla: `hedy account remove {id} --reassign <otra>`",
                    "or move them to another one as you remove it: `hedy account remove {id} --reassign <other>`"
                )
            )
        }
        result => result?,
    };
    let label = account_label(&s, &account);
    println!(
        "{} {}",
        s.ok("✔"),
        tr!("Cuenta quitada: {label}", "Account removed: {label}")
    );
    if let Credentials::Subscription(ConfigFolder::Managed(folder)) = &account.credentials {
        let folder = tilde(folder);
        println!(
            "{}",
            s.muted(tr!(
                "Su carpeta (con el login) sigue en {folder}. Bórrala tú si ya no la necesitas.",
                "Its folder (with the login) is still at {folder}. Delete it yourself if you no longer need it."
            ))
        );
    }
    Ok(())
}

pub fn rename_account(hedy: &Hedy, id: &str, name: &str) -> Result<()> {
    let s = Style::for_stdout();
    let account = hedy.rename_account(id, name)?;
    let label = account_label(&s, &account);
    println!(
        "{} {}",
        s.ok("✔"),
        tr!("Cuenta renombrada: {label}", "Account renamed: {label}")
    );
    Ok(())
}

pub fn set_default(hedy: &Hedy, id: Option<&str>) -> Result<()> {
    let s = Style::for_stdout();
    hedy.set_setting(Setting::DefaultAccount, id)?;
    match id {
        Some(id) => {
            let label = account_label(&s, &hedy.account(id)?);
            println!(
                "{} {}",
                s.ok("✔"),
                tr!("Cuenta por defecto: {label}", "Default account: {label}")
            );
        }
        None => println!("{}", tr!("Sin cuenta por defecto.", "No default account.")),
    }
    Ok(())
}

pub fn use_account(hedy: &Hedy, dir: &Path, id: &str, protect: Option<bool>) -> Result<()> {
    let s = Style::for_stdout();
    let project = hedy.use_account(dir, id, protect)?;
    let account = hedy.account(id)?;
    let name = s.bold(&project.name);
    let path = s.muted(short_path(&project.path));
    let label = account_label(&s, &account);
    let lock = if project.protected {
        s.warn(tr!(" · protegido", " · protected"))
    } else {
        String::new()
    };
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "{name} {path} usa {label}{lock}",
            "{name} {path} uses {label}{lock}"
        )
    );
    Ok(())
}

/// `hedy new`: a new folder with git, registered with its account.
pub fn new_project(
    hedy: &Hedy,
    dir: &Path,
    name: &str,
    parent: Option<std::path::PathBuf>,
    account: Option<String>,
    protect: bool,
) -> Result<()> {
    let s = Style::for_stdout();
    let parent = match parent {
        // Relative to the folder the command runs from.
        Some(parent) => dir.join(parent),
        None => match hedy.default_project_parent()? {
            Some(parent) => parent,
            None => bail!(tr!(
                "no sé dónde crearlo: indica la carpeta con --in",
                "I do not know where to create it: give the folder with --in"
            )),
        },
    };
    let project = hedy.new_project(NewProject {
        name: name.to_owned(),
        parent,
        account,
        protect,
    })?;
    let title = s.bold(&project.name);
    let path = s.muted(short_path(&project.path));
    println!(
        "{} {}",
        s.ok("✔"),
        tr!("{title} creado en {path}", "{title} created in {path}")
    );
    match &project.account {
        Some(id) => {
            let account = hedy.account(id.as_str())?;
            let label = account_label(&s, &account);
            let lock = if project.protected {
                s.warn(tr!(" · protegido", " · protected"))
            } else {
                String::new()
            };
            println!("  {}", tr!("usa {label}{lock}", "uses {label}{lock}"));
        }
        None => println!(
            "  {}",
            s.muted(tr!(
                "sin cuenta todavía: asígnale una con `hedy use <cuenta>`",
                "no account yet: assign one with `hedy use <account>`"
            ))
        ),
    }
    let cd = format!("cd {}", tilde(&project.path));
    println!(
        "  {}",
        s.muted(tr!(
            "Entra con `{cd}` o ábrelo en la app de Hedy.",
            "Go in with `{cd}` or open it in the Hedy app."
        ))
    );
    Ok(())
}

pub fn run(
    hedy: &Hedy,
    dir: &Path,
    account: Option<&str>,
    yes: bool,
    args: Vec<String>,
) -> Result<()> {
    let s = Style::for_stderr();
    let resolved = hedy.resolve_run(dir, account, args)?;
    if !crate::usage::confirm_run(hedy, &resolved, yes) {
        return Ok(());
    }
    let place = resolved
        .project
        .as_ref()
        .map(|p| {
            let name = &p.name;
            tr!(" en {name}", " in {name}")
        })
        .unwrap_or_default();
    eprintln!(
        "{} {} {} {}",
        s.accent("▶"),
        s.chip(resolved.account.color),
        s.bold(&resolved.account.name),
        s.muted(format!("· {}{place}", resolved.spec.program))
    );
    Err(hedy.exec(&resolved).into())
}

fn category_label(category: Category) -> String {
    match category {
        Category::Decision => tr!("Decisión", "Decision"),
        Category::Convention => tr!("Convención", "Convention"),
        Category::Rule => tr!("Regla", "Rule"),
        Category::Preference => tr!("Preferencia", "Preference"),
    }
}

/// Width of the `#12` column.
const ID_WIDTH: usize = 5;
const NOTE_WIDTH: usize = 68;

/// `#12  Decisión · pagos/stripe · Codex`, then the text, wrapped.
fn print_note(s: &Style, note: &Note) {
    let id = format!("#{}", note.id);
    let mut details = vec![category_label(note.category)];
    if let Some(topic) = &note.topic {
        details.push(topic.clone());
    }
    details.push(if note.author == USER_AUTHOR {
        tr!("tú", "you")
    } else {
        note.author.clone()
    });
    if note.project.is_none() {
        details.push(tr!("todos los proyectos", "all projects"));
    }
    println!(
        "  {} {}",
        pad(&s.bold(&id), id.chars().count(), ID_WIDTH),
        s.muted(details.join(" · "))
    );
    for line in wrap(&note.text, NOTE_WIDTH) {
        println!("  {} {line}", " ".repeat(ID_WIDTH));
    }
}

/// What a proposal changes, or the notes it looks like, under it.
fn print_proposal(s: &Style, proposal: &Proposal) {
    print_note(s, &proposal.note);
    let indent = " ".repeat(ID_WIDTH);
    if let Some(old) = &proposal.replaces {
        let id = old.id;
        let label = tr!("cambia #{id}, que dice:", "changes #{id}, which says:");
        println!("  {indent} {}", s.warn(label));
        for line in wrap(&old.text, NOTE_WIDTH - 2) {
            println!("  {indent}   {}", s.muted(line));
        }
    }
    for other in &proposal.similar {
        let id = other.id;
        let text = fit(&other.text, NOTE_WIDTH - 20);
        println!(
            "  {indent} {}",
            s.muted(tr!("parecida a #{id}: {text}", "similar to #{id}: {text}"))
        );
    }
}

pub fn memory_list(hedy: &Hedy, dir: &Path) -> Result<()> {
    let s = Style::for_stdout();
    let Some(project) = hedy.project_for(dir)? else {
        bail!(
            "{}",
            tr!(
                "esta carpeta no es un proyecto de Hedy; usa `hedy use <cuenta>` primero",
                "this folder is not a Hedy project; use `hedy use <account>` first"
            )
        );
    };
    let memory = hedy.memory(&project.path)?;
    let name = s.bold(&project.name);
    if memory.notes.is_empty() && memory.proposed.is_empty() {
        let mut text = vec![tr!(
            "Todavía no hay notas en la memoria de {name}.",
            "{name}'s memory has no notes yet."
        )];
        if s.enabled() {
            text.push(s.muted(tr!(
                "Tus IAs propondrán decisiones mientras trabajan: nada se guarda sin tu aprobación.",
                "Your AIs will propose decisions as they work: nothing is kept without your approval."
            )));
        }
        mascot::print_beside(&s, Mood::Sleepy, &text);
        return Ok(());
    }
    println!();
    println!(
        "  {}  {}",
        tr!("Memoria de {name}", "{name} memory"),
        s.muted(short_path(&project.path))
    );
    if !memory.proposed.is_empty() {
        println!(
            "\n{}",
            s.section(&tr!(
                "Propuestas · para aprobar",
                "Proposals · awaiting approval"
            ))
        );
        for proposal in &memory.proposed {
            print_proposal(&s, proposal);
        }
    }
    if !memory.notes.is_empty() {
        println!("\n{}", s.section(&tr!("Aprobadas", "Approved")));
        for note in &memory.notes {
            print_note(&s, note);
        }
    }
    println!();
    if !memory.proposed.is_empty() {
        let line = tr!(
            "Aprueba con `hedy memory approve <id>` o rechaza con `hedy memory reject <id>`.",
            "Approve with `hedy memory approve <id>` or reject with `hedy memory reject <id>`."
        );
        println!("  {}\n", hint(&s, &line));
    }
    Ok(())
}

/// `hedy memory add`: a note of the user's own, approved at once (only an
/// AI's notes wait as proposals). In the current project, or for all of them.
pub fn memory_add(hedy: &Hedy, dir: &Path, text: &str, kind: &str, global: bool) -> Result<()> {
    let s = Style::for_stdout();
    let category: Category = kind.parse()?;
    let project = if global {
        None
    } else {
        match hedy.project_for(dir)? {
            Some(project) => Some(project),
            None => bail!(
                "{}",
                tr!(
                    "esta carpeta no es un proyecto de Hedy: usa `--global` para todos tus proyectos, o `hedy use <cuenta>` primero",
                    "this folder is not a Hedy project: use `--global` for all your projects, or `hedy use <account>` first"
                )
            ),
        }
    };
    let note = hedy.add_note(project.as_ref().map(|p| p.path.as_path()), text, category)?;
    let id = note.id;
    let kind = category_label(note.category).to_lowercase();
    let place = match &project {
        Some(project) => {
            let name = s.bold(&project.name);
            tr!("en la memoria de {name}", "in {name}'s memory")
        }
        None => tr!("para todos tus proyectos", "for all your projects"),
    };
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "Nota #{id} guardada {place} ({kind}).",
            "Note #{id} saved {place} ({kind})."
        )
    );
    println!(
        "  {}",
        hint(
            &s,
            &tr!(
                "Tus IAs la leen desde su próxima tarea. Mírala con `hedy memory list`.",
                "Your AIs read it from their next task. See it with `hedy memory list`."
            )
        )
    );
    Ok(())
}

pub fn memory_approve(hedy: &Hedy, id: i64) -> Result<()> {
    refuse_in_agent_session()?;
    let s = Style::for_stdout();
    let note = hedy.approve_note(id)?;
    let text = s.muted(fit(&note.text, NOTE_WIDTH));
    let done = if note.id == id {
        tr!("Nota #{id} aprobada: {text}", "Note #{id} approved: {text}")
    } else {
        let old = note.id;
        tr!(
            "Nota #{old} actualizada: {text}",
            "Note #{old} updated: {text}"
        )
    };
    println!("{} {done}", s.ok("✔"));
    Ok(())
}

pub fn memory_reject(hedy: &Hedy, id: i64) -> Result<()> {
    let s = Style::for_stdout();
    hedy.reject_note(id)?;
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "Propuesta #{id} rechazada; la memoria no cambió.",
            "Proposal #{id} rejected; the memory did not change."
        )
    );
    Ok(())
}

pub(crate) fn project_here(hedy: &Hedy, dir: &Path) -> Result<Project> {
    match hedy.project_for(dir)? {
        Some(project) => Ok(project),
        None => bail!(
            "{}",
            tr!(
                "esta carpeta no es un proyecto de Hedy; usa `hedy use <cuenta>` primero",
                "this folder is not a Hedy project; use `hedy use <account>` first"
            )
        ),
    }
}

fn print_skill_line(s: &Style, skill: &Skill) {
    let id = format!("#{}", skill.id);
    let mut details = vec![if skill.author == USER_AUTHOR {
        tr!("tú", "you")
    } else {
        skill.author.clone()
    }];
    if skill.project.is_none() {
        details.push(tr!("todos los proyectos", "all projects"));
    }
    println!(
        "  {} {}  {}",
        pad(&s.bold(&id), id.chars().count(), ID_WIDTH),
        s.bold(&skill.name),
        s.muted(details.join(" · "))
    );
    let description = crate::team::clean(&skill.description);
    for line in wrap(&description, NOTE_WIDTH) {
        println!("  {} {line}", " ".repeat(ID_WIDTH));
    }
}

/// Tells what happened to the CLIs' skill files, warning about the user's
/// own files that were left alone.
pub(crate) fn print_skill_files(s: &Style, files: &SkillFiles) {
    for path in &files.written {
        let path = short_path(path);
        println!("  {}", s.muted(tr!("escrita {path}", "wrote {path}")));
    }
    for path in &files.removed {
        let path = short_path(path);
        println!("  {}", s.muted(tr!("borrada {path}", "removed {path}")));
    }
    for path in &files.skipped {
        let path = short_path(path);
        println!(
            "  {} {}",
            s.warn("!"),
            tr!(
                "{path} ya existe y no es de Hedy: no se tocó (renombra la habilidad para tener las dos)",
                "{path} already exists and is not Hedy's: left alone (rename the skill to keep both)"
            )
        );
    }
}

pub fn skills_list(hedy: &Hedy, dir: &Path) -> Result<()> {
    let s = Style::for_stdout();
    let project = project_here(hedy, dir)?;
    let view = hedy.skills(&project.path)?;
    let name = s.bold(&project.name);
    if view.approved.is_empty() && view.proposed.is_empty() {
        let mut text = vec![tr!(
            "Todavía no hay habilidades en {name}.",
            "{name} has no skills yet."
        )];
        if s.enabled() {
            text.push(s.muted(tr!(
                "Cuando una IA descubra un procedimiento reutilizable te lo propondrá: nada se usa sin tu aprobación.",
                "When an AI works out a reusable procedure it will propose it: nothing is used without your approval."
            )));
        }
        mascot::print_beside(&s, Mood::Sleepy, &text);
        return Ok(());
    }
    println!();
    println!(
        "  {}  {}",
        tr!("Habilidades de {name}", "{name} skills"),
        s.muted(short_path(&project.path))
    );
    if !view.proposed.is_empty() {
        println!(
            "\n{}",
            s.section(&tr!(
                "Propuestas · para aprobar",
                "Proposals · awaiting approval"
            ))
        );
        for proposal in &view.proposed {
            print_skill_line(&s, &proposal.skill);
            if let Some(old) = &proposal.replaces {
                let indent = " ".repeat(ID_WIDTH);
                let (id, name) = (old.id, &old.name);
                let label = tr!(
                    "actualiza #{id}; mira el cambio con `hedy skills show {name}`",
                    "updates #{id}; see the change with `hedy skills show {name}`"
                );
                println!("  {indent} {}", s.warn(label));
            }
        }
    }
    if !view.approved.is_empty() {
        println!("\n{}", s.section(&tr!("Aprobadas", "Approved")));
        for skill in &view.approved {
            print_skill_line(&s, skill);
        }
    }
    println!();
    if !view.proposed.is_empty() {
        let line = tr!(
            "Aprueba con `hedy skills approve <id>` o rechaza con `hedy skills reject <id>`.",
            "Approve with `hedy skills approve <id>` or reject with `hedy skills reject <id>`."
        );
        println!("  {}\n", hint(&s, &line));
    }
    Ok(())
}

fn print_skill_body(s: &Style, body: &str) {
    // An agent's or an imported text: hidden characters are shown as
    // ⟦U+…⟧, so no escape reaches the terminal and nothing hides.
    for line in body.lines() {
        println!("    {}", hedy_core::domain::team::reveal_hidden(line));
    }
    if body.is_empty() {
        println!("    {}", s.muted("—"));
    }
}

pub fn skills_show(hedy: &Hedy, dir: &Path, name: &str) -> Result<()> {
    let s = Style::for_stdout();
    let project = project_here(hedy, dir)?;
    let skill = hedy.skill_named(&project.path, name)?;
    println!();
    print_skill_line(&s, &skill);
    let status = match skill.status {
        SkillStatus::Approved => tr!("aprobada", "approved"),
        SkillStatus::Proposed => tr!("propuesta", "proposal"),
    };
    println!("  {} {}", " ".repeat(ID_WIDTH), s.muted(status));
    if let Some(result) = hedy.skill_trial(skill.id)? {
        let verdict = crate::skill_trial::verdict(&s, &result);
        println!(
            "  {} {} {verdict} · {}",
            " ".repeat(ID_WIDTH),
            s.muted(tr!("Probada:", "Tried:")),
            result.summary()
        );
    }
    println!();
    print_skill_body(&s, &skill.body);
    // Proposed updates of this skill, with their new text.
    let view = hedy.skills(&project.path)?;
    for proposal in view
        .proposed
        .iter()
        .filter(|p| p.replaces.as_ref().is_some_and(|old| old.id == skill.id))
    {
        let id = proposal.skill.id;
        let author = &proposal.skill.author;
        println!(
            "\n{}",
            s.section(&tr!(
                "Actualización propuesta #{id} · {author}",
                "Proposed update #{id} · {author}"
            ))
        );
        if proposal.skill.description != skill.description {
            println!("  {}", crate::team::clean(&proposal.skill.description));
        }
        print_skill_body(&s, &proposal.skill.body);
    }
    println!();
    Ok(())
}

/// What only the user may do (rule 6) is refused in a session Hedy started
/// for an AI: an agent cannot approve through a shell command.
pub(crate) fn refuse_in_agent_session() -> Result<()> {
    if std::env::var_os(hedy_core::domain::env::AGENT_SESSION).is_some() {
        bail!(
            "{}",
            tr!(
                "una IA no puede aprobar, importar, publicar, dar acceso ni quitar: hazlo tú desde tu terminal o desde la app",
                "an AI cannot approve, import, publish, grant access or remove: do it yourself from your terminal or the app"
            )
        );
    }
    Ok(())
}

pub fn skills_approve(hedy: &Hedy, id: i64) -> Result<()> {
    refuse_in_agent_session()?;
    let s = Style::for_stdout();
    let change = hedy.approve_skill(id)?;
    let name = s.bold(&change.skill.name);
    let done = if change.skill.id == id {
        tr!("Habilidad {name} aprobada.", "Skill {name} approved.")
    } else {
        tr!("Habilidad {name} actualizada.", "Skill {name} updated.")
    };
    println!("{} {done}", s.ok("✔"));
    println!(
        "  {}",
        s.muted(tr!(
            "Tus IAs la usan dentro de Hedy; tu Claude Code o Codex de siempre no la ven.",
            "Your AIs use it inside Hedy; your usual Claude Code or Codex do not see it."
        ))
    );
    print_skill_files(&s, &change.files);
    Ok(())
}

pub fn skills_reject(hedy: &Hedy, id: i64) -> Result<()> {
    let s = Style::for_stdout();
    hedy.reject_skill(id)?;
    println!(
        "{} {}",
        s.ok("✔"),
        tr!(
            "Propuesta #{id} rechazada; las habilidades no cambiaron.",
            "Proposal #{id} rejected; the skills did not change."
        )
    );
    Ok(())
}

pub fn skills_remove(hedy: &Hedy, dir: &Path, name: &str) -> Result<()> {
    let s = Style::for_stdout();
    let project = project_here(hedy, dir)?;
    let skill = hedy.skill_named(&project.path, name)?;
    let files = hedy.remove_skill(skill.id)?;
    let name = s.bold(&skill.name);
    println!(
        "{} {}",
        s.ok("✔"),
        tr!("Habilidad {name} borrada.", "Skill {name} removed.")
    );
    print_skill_files(&s, &files);
    Ok(())
}

fn area_title(area: CheckArea) -> String {
    match area {
        CheckArea::Cli => tr!("CLIs oficiales", "Official CLIs"),
        CheckArea::Account => tr!("Cuentas", "Accounts"),
        CheckArea::Hedy => "Hedy".into(),
        CheckArea::Environment => tr!("Entorno", "Environment"),
    }
}

fn level_mark(s: &Style, level: CheckLevel) -> String {
    match level {
        CheckLevel::Ok => s.ok("✔"),
        CheckLevel::Info => s.accent("i"),
        CheckLevel::Warning => s.warn("!"),
        CheckLevel::Error => s.error("✗"),
    }
}

/// "2 avisos, 1 error"; `None` when there are neither.
fn doctor_summary(report: &DoctorReport) -> Option<String> {
    let (warnings, errors) = (
        report.count(CheckLevel::Warning),
        report.count(CheckLevel::Error),
    );
    let warnings = match warnings {
        0 => None,
        1 => Some(tr!("1 aviso", "1 warning")),
        n => Some(tr!("{n} avisos", "{n} warnings")),
    };
    let errors = match errors {
        0 => None,
        1 => Some(tr!("1 error", "1 error")),
        n => Some(tr!("{n} errores", "{n} errors")),
    };
    let parts: Vec<String> = warnings.into_iter().chain(errors).collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Widest subject shown before the message; longer ones are cut.
const SUBJECT_WIDTH: usize = 28;

/// Prints the report. Returns `false` when something is broken (an error).
/// With `offline`, no API key is tried (no call leaves this PC).
pub fn doctor(hedy: &Hedy, json: bool, offline: bool) -> Result<bool> {
    if json {
        let report = hedy.doctor_with(!offline)?;
        let checks: Vec<serde_json::Value> = report
            .checks
            .iter()
            .map(|c| {
                serde_json::json!({
                    "area": c.area.as_str(),
                    "subject": c.subject,
                    "level": c.level.as_str(),
                    "message": c.message,
                    "fix": c.fix,
                })
            })
            .collect();
        let json = serde_json::json!({
            "healthy": !report.has_errors(),
            "warnings": report.count(CheckLevel::Warning),
            "errors": report.count(CheckLevel::Error),
            "checks": checks,
        });
        println!("{}", serde_json::to_string_pretty(&json)?);
        return Ok(!report.has_errors());
    }
    let s = Style::for_stdout();
    let report = spinner::while_running(
        &tr!(
            "Revisando las CLIs, las cuentas y Hedy…",
            "Checking the CLIs, the accounts and Hedy…"
        ),
        || hedy.doctor_with(!offline),
    )?;

    let width = report
        .checks
        .iter()
        .map(|c| c.subject.chars().count())
        .max()
        .unwrap_or(0)
        .min(SUBJECT_WIDTH);
    for area in CheckArea::ALL {
        let checks: Vec<_> = report.in_area(area).collect();
        if checks.is_empty() {
            continue;
        }
        println!("\n{}", s.section(&area_title(area)));
        for check in checks {
            let subject = fit(&check.subject, width);
            let len = subject.chars().count();
            let message = match check.level {
                CheckLevel::Ok | CheckLevel::Info => s.muted(&check.message),
                CheckLevel::Warning | CheckLevel::Error => check.message.clone(),
            };
            println!(
                "  {} {}  {message}",
                level_mark(&s, check.level),
                pad(&s.bold(&subject), len, width)
            );
            if let Some(fix) = &check.fix {
                println!("    {} {}", s.accent("→"), s.command(fix));
            }
        }
    }
    println!();

    match doctor_summary(&report) {
        None => mascot::print_beside(
            &s,
            Mood::Happy,
            &[s.ok(tr!("✔ Todo en orden.", "✔ All good."))],
        ),
        Some(summary) => {
            let summary = if report.has_errors() {
                s.error(format!("✗ {summary}"))
            } else {
                s.warn(format!("! {summary}"))
            };
            println!("  {summary}");
            if s.enabled() {
                println!();
            }
        }
    }
    Ok(!report.has_errors())
}

/// `hedy flow list`: Hedy's templates, then the project's flows and the global ones.
pub fn flow_list(hedy: &Hedy, dir: &Path) -> Result<()> {
    let s = Style::for_stdout();
    let project = hedy.project_for(dir)?;
    let path = project.as_ref().map(|p| p.path.as_path());
    let flows = hedy.offered_flows(path)?;
    println!();
    for (scope, title) in [
        (
            FlowScope::Hedy,
            tr!("Plantillas de Hedy", "Hedy's templates"),
        ),
        (
            FlowScope::Project,
            match &project {
                Some(p) => {
                    let name = &p.name;
                    tr!("Del proyecto {name}", "For project {name}")
                }
                None => String::new(),
            },
        ),
        (
            FlowScope::Global,
            tr!("Para todos los proyectos", "For every project"),
        ),
        (FlowScope::Team, tr!("Del equipo", "The team's")),
    ] {
        let here: Vec<_> = flows.iter().filter(|f| f.scope == scope).collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", s.section(&title));
        for entry in here {
            let steps = entry.flow.seats().count();
            let steps = if steps == 1 {
                tr!("1 rol", "1 role")
            } else {
                tr!("{steps} roles", "{steps} roles")
            };
            let key = format!("{} · ", entry.key);
            println!(
                "  {}  {}",
                s.bold(&entry.flow.name),
                s.muted(format!("{key}{steps}"))
            );
            if !entry.summary.is_empty() {
                for line in wrap(&entry.summary, TEMPLATE_WIDTH) {
                    println!("    {}", s.muted(line));
                }
            }
        }
        println!();
    }
    let line = tr!(
        "`hedy flow show <nombre>` muestra uno como texto.",
        "`hedy flow show <name>` shows one as text."
    );
    println!("  {}\n", hint(&s, &line));
    Ok(())
}

/// `hedy flow show <name>`: the flow as text.
pub fn flow_show(hedy: &Hedy, dir: &Path, name: &str) -> Result<()> {
    let project = hedy.project_for(dir)?;
    let text = hedy.flow_text(project.as_ref().map(|p| p.path.as_path()), name)?;
    print!("{text}");
    if !text.ends_with('\n') {
        println!();
    }
    Ok(())
}

/// The project of `dir`, or why templates for it cannot be used.
fn template_project(hedy: &Hedy, dir: &Path) -> Result<hedy_core::domain::Project> {
    match hedy.project_for(dir)? {
        Some(project) => Ok(project),
        None => bail!(
            "{}",
            tr!(
                "esta carpeta no es un proyecto de Hedy; usa `hedy use <cuenta>` primero o quita --project",
                "this folder is not a Hedy project; use `hedy use <account>` first or drop --project"
            )
        ),
    }
}

const TEMPLATE_WIDTH: usize = 68;

/// `Escribir pruebas  ejemplo · {archivo}`, then the text, wrapped.
fn print_template(s: &Style, template: &PromptTemplate) {
    let mut details = Vec::new();
    if template.builtin.is_some() {
        details.push(tr!("ejemplo", "example"));
    }
    let placeholders: Vec<String> = template
        .placeholders()
        .iter()
        .map(|p| format!("{{{p}}}"))
        .collect();
    if !placeholders.is_empty() {
        details.push(placeholders.join(" "));
    }
    println!(
        "  {}  {}",
        s.bold(&template.name),
        s.muted(details.join(" · "))
    );
    for line in wrap(&template.text, TEMPLATE_WIDTH) {
        println!("    {}", s.muted(line));
    }
}

pub fn template_list(hedy: &Hedy, dir: &Path) -> Result<()> {
    let s = Style::for_stdout();
    let project = hedy.project_for(dir)?;
    let templates = hedy.templates(TemplateScope::For(
        project.as_ref().map(|p| p.path.as_path()),
    ))?;
    if templates.is_empty() {
        let text = vec![
            tr!("Todavía no hay plantillas.", "There are no templates yet."),
            s.muted(tr!(
                "Agrega una con `hedy template add <nombre> --text \"…\"`.",
                "Add one with `hedy template add <name> --text \"…\"`."
            )),
        ];
        mascot::print_beside(&s, Mood::Sleepy, &text);
        return Ok(());
    }
    let (own, global): (Vec<_>, Vec<_>) = templates.iter().partition(|t| t.project.is_some());
    println!();
    if let Some(project) = &project
        && !own.is_empty()
    {
        let name = &project.name;
        println!(
            "{}",
            s.section(&tr!("Del proyecto {name}", "For project {name}"))
        );
        for template in own {
            print_template(&s, template);
        }
        println!();
    }
    if !global.is_empty() {
        println!(
            "{}",
            s.section(&tr!("Para todos los proyectos", "For every project"))
        );
        for template in global {
            print_template(&s, template);
        }
        println!();
    }
    let line = tr!(
        "En el chat de Hedy, escribe / al empezar un mensaje para usarlas.",
        "In Hedy's chat, type / at the start of a message to use them."
    );
    println!("  {}\n", hint(&s, &line));
    Ok(())
}

pub fn template_add(
    hedy: &Hedy,
    dir: &Path,
    name: &str,
    for_project: bool,
    text: &str,
) -> Result<()> {
    let s = Style::for_stdout();
    let project = if for_project {
        Some(template_project(hedy, dir)?)
    } else {
        None
    };
    let template = hedy.add_template(NewTemplate {
        project: project.as_ref().map(|p| p.path.clone()),
        name: name.into(),
        text: text.into(),
    })?;
    let name = s.bold(&template.name);
    let done = match &project {
        Some(project) => {
            let project = &project.name;
            tr!(
                "Plantilla {name} guardada para {project}.",
                "Template {name} saved for {project}."
            )
        }
        None => tr!(
            "Plantilla {name} guardada para todos los proyectos.",
            "Template {name} saved for every project."
        ),
    };
    println!("{} {done}", s.ok("✔"));
    let placeholders = template.placeholders();
    if !placeholders.is_empty() {
        let list = placeholders
            .iter()
            .map(|p| format!("{{{p}}}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "  {}",
            s.muted(tr!(
                "Al usarla, Hedy te pedirá: {list}",
                "When you use it, Hedy will ask you for: {list}"
            ))
        );
    }
    Ok(())
}

pub fn template_remove(hedy: &Hedy, dir: &Path, name: &str, for_project: bool) -> Result<()> {
    let s = Style::for_stdout();
    let project = if for_project {
        Some(template_project(hedy, dir)?.path)
    } else {
        None
    };
    let template = hedy
        .templates(TemplateScope::All)?
        .into_iter()
        .find(|t| t.project == project && hedy_core::domain::template::same_name(&t.name, name))
        .ok_or_else(|| {
            hedy_core::application::AppError::TemplateNotFound(name.trim().to_owned())
        })?;
    hedy.remove_template(&template.id)?;
    let name = s.bold(&template.name);
    println!(
        "{} {}",
        s.ok("✔"),
        tr!("Plantilla {name} borrada.", "Template {name} deleted.")
    );
    Ok(())
}

pub fn config_get(hedy: &Hedy, key: &str) -> Result<()> {
    match hedy.setting(key.parse()?)? {
        Some(v) => println!("{v}"),
        None => println!(
            "{}",
            Style::for_stdout().muted(tr!("(sin valor)", "(no value)"))
        ),
    }
    Ok(())
}

/// `None` clears the setting.
pub fn config_set(hedy: &Hedy, key: &str, value: Option<&str>) -> Result<()> {
    Ok(hedy.set_setting(key.parse()?, value)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hedy_core::domain::UsageSample;
    use hedy_core::domain::metrics::{ProjectUsage, by_client};

    #[test]
    fn long_text_is_wrapped_and_cut() {
        assert_eq!(
            wrap("uno dos tres cuatro", 8),
            ["uno dos", "tres", "cuatro"]
        );
        assert_eq!(fit("tienda-online", 20), "tienda-online");
        assert_eq!(fit("tienda-online", 7), "tienda…");
    }

    #[test]
    fn doctor_summary_counts_warnings_and_errors() {
        use hedy_core::application::Check;
        let check = |level| Check {
            area: CheckArea::Cli,
            subject: "x".into(),
            level,
            message: String::new(),
            fix: None,
        };
        let report = |levels: &[CheckLevel]| DoctorReport {
            checks: levels.iter().map(|l| check(*l)).collect(),
        };
        assert_eq!(
            doctor_summary(&report(&[CheckLevel::Ok, CheckLevel::Info])),
            None
        );
        // "2 avisos, 1 error" or "2 warnings, 1 error": another test may
        // switch the process-wide language.
        let summary = doctor_summary(&report(&[
            CheckLevel::Warning,
            CheckLevel::Warning,
            CheckLevel::Error,
        ]))
        .unwrap();
        assert!(
            summary.starts_with("2 ") && summary.ends_with(", 1 error"),
            "{summary}"
        );
    }

    #[test]
    fn durations_read_short() {
        assert_eq!(duration(42), "42 s");
        assert_eq!(duration(185), "3 min");
        assert_eq!(duration(3_600), "1 h");
        assert_eq!(duration(7_500), "2 h 5 min");
        assert_eq!(duration(200_000), "2 d");
        assert_eq!(duration(-5), "0 s");
    }

    #[test]
    fn hints_keep_their_backticks_without_colors() {
        assert_eq!(hint(&Style::plain(), "usa `hedy run`"), "usa `hedy run`");
    }

    fn usage_of(
        project: &str,
        client: Option<&str>,
        tokens: u64,
        cost: Option<f64>,
    ) -> ProjectUsage {
        ProjectUsage {
            project: format!("/code/{project}").into(),
            name: project.into(),
            client: client.map(str::to_owned),
            usage: UsageSample {
                input_tokens: tokens,
                cost_usd: cost,
                ..UsageSample::default()
            },
        }
    }

    fn report(projects: Vec<ProjectUsage>) -> String {
        let summary = UsageSummary {
            since: 0,
            clients: by_client(&projects),
            projects,
        };
        summary_report(&Style::plain(), &summary, "esta semana").join("\n")
    }

    #[test]
    fn summary_talks_about_tokens_and_hides_unused_parts() {
        let text = report(vec![usage_of("agenda", None, 4_000, None)]);
        assert!(text.contains("Uso esta semana  4 k tokens"), "{text}");
        assert!(!text.contains('$'), "no cost without an API key: {text}");
        assert!(!text.contains("Por cliente"), "no client set: {text}");
        assert!(text.contains("Por proyecto"));
        assert!(text.contains("`hedy client <nombre>`"));
    }

    #[test]
    fn summary_shows_the_api_key_cost_as_an_estimate() {
        let text = report(vec![
            usage_of("agenda", Some("Estudio Norte"), 4_000, Some(1.5)),
            usage_of("citas", None, 2_000, None),
        ]);
        assert!(text.contains("$1,50 de costo estimado (API key)"), "{text}");
        assert!(text.contains("Por cliente"));
        assert!(text.contains("Estudio Norte"));
        assert!(text.contains("Sin cliente"));
        assert!(text.contains("solo cuenta las cuentas con API key"));
        assert!(!text.contains("`hedy client <nombre>`"));
    }
}
