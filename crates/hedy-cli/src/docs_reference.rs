//! The command reference of the documentation site, made from the help itself.
//!
//! One page per top-level command, in English and Spanish, under
//! `site/src/content/docs/[es/]reference/cli/`. A test fails when the pages
//! and the help differ; `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli
//! docs_reference` writes them again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use clap::{Arg, Command as ClapCommand};
use hedy_core::i18n::{self, Language};
use hedy_core::tr;

use crate::cli::{Cli, HELP_LANGUAGE, command_groups};

/// Every page of both languages, by path under `site/src/content/docs`.
fn all_pages() -> BTreeMap<PathBuf, String> {
    let _language = HELP_LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    let mut pages = BTreeMap::new();
    for language in [Language::English, Language::Spanish] {
        i18n::set_language(language);
        pages.extend(pages_in(language));
    }
    i18n::set_language(Language::Spanish);
    pages
}

fn reference_dir(language: Language) -> PathBuf {
    match language {
        Language::English => PathBuf::from("reference/cli"),
        Language::Spanish => PathBuf::from("es/reference/cli"),
    }
}

/// The pages of one language, with the help in the current language.
fn pages_in(language: Language) -> BTreeMap<PathBuf, String> {
    let mut root = Cli::full_command();
    root.build();
    let base = match language {
        Language::English => "/hedy/reference/cli",
        Language::Spanish => "/hedy/es/reference/cli",
    };
    let dir = reference_dir(language);
    let mut pages = BTreeMap::new();
    pages.insert(dir.join("index.md"), index_page(&root, base));
    let names = command_groups()
        .into_iter()
        .flat_map(|(_, names)| names.iter().copied())
        .filter(|name| *name != "help");
    for (order, name) in names.enumerate() {
        let command = root
            .find_subcommand(name)
            .expect("every grouped command exists");
        pages.insert(
            dir.join(format!("{name}.md")),
            command_page(command, order + 1),
        );
    }
    pages
}

const NOTICE: &str = "<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->";

fn front_matter(title: &str, description: &str, label: Option<&str>, order: usize) -> String {
    let label = label.map_or(String::new(), |l| format!("  label: {}\n", yaml(l)));
    format!(
        "---\ntitle: {}\ndescription: {}\nsidebar:\n{label}  order: {order}\n---\n\n{NOTICE}\n\n",
        yaml(title),
        yaml(description)
    )
}

/// A double-quoted YAML string.
fn yaml(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Markdown prose: `<` would start an HTML tag.
fn prose(text: &str) -> String {
    text.replace('<', "&lt;")
}

fn about(command: &ClapCommand) -> String {
    command
        .get_long_about()
        .or(command.get_about())
        .map(|a| a.to_string().trim().to_owned())
        .unwrap_or_default()
}

fn index_page(root: &ClapCommand, base: &str) -> String {
    let mut text = front_matter(
        &tr!("Referencia de comandos", "Command reference"),
        &tr!(
            "Todos los comandos de hedy, con sus opciones, tal como los muestra su ayuda.",
            "Every hedy command and its options, exactly as its help shows them."
        ),
        Some(&tr!("Resumen", "Overview")),
        0,
    );
    text.push_str(&tr!(
        "Cada página sale de la ayuda del propio `hedy`: es lo mismo que ves con `hedy <comando> --help`, en tu idioma.\n\n",
        "Each page comes from `hedy`'s own help: it is what you see with `hedy <command> --help`, in your language.\n\n"
    ));
    text.push_str(&usage_block(root));
    for (title, names) in command_groups() {
        text.push_str(&format!("## {title}\n\n"));
        for name in names.iter().filter(|n| **n != "help") {
            let Some(command) = root.find_subcommand(name) else {
                continue;
            };
            text.push_str(&format!(
                "- [`hedy {name}`]({base}/{name}/): {}\n",
                prose(&first_line(&about(command)))
            ));
        }
        text.push('\n');
    }
    text.push_str(&format!(
        "## {}\n\n",
        tr!("Opciones globales", "Global options")
    ));
    text.push_str(&tr!(
        "Valen para todos los comandos.\n\n",
        "They work with every command.\n\n"
    ));
    let globals: Vec<&Arg> = root
        .get_arguments()
        .filter(|arg| !arg.is_hide_set() && !arg.is_positional())
        .collect();
    text.push_str(&arg_list(&globals));
    text.push_str(&after_help(root));
    text
}

fn command_page(command: &ClapCommand, order: usize) -> String {
    let name = command.get_name();
    let mut text = front_matter(
        &format!("hedy {name}"),
        &first_line(&about(command)),
        None,
        order,
    );
    section(command, &mut text, 2);
    text
}

/// One command and, below it, each of its subcommands under a heading.
fn section(command: &ClapCommand, text: &mut String, level: usize) {
    let summary = about(command);
    if !summary.is_empty() {
        text.push_str(&format!("{}\n\n", prose(&summary)));
    }
    text.push_str(&usage_block(command));
    let mut args: Vec<&Arg> = command.get_arguments().filter(|a| shown(a)).collect();
    args.sort_by_key(|a| a.get_display_order());
    let (positionals, options): (Vec<&Arg>, Vec<&Arg>) =
        args.into_iter().partition(|a| a.is_positional());
    if !positionals.is_empty() {
        text.push_str(&format!("**{}**\n\n", tr!("Argumentos", "Arguments")));
        text.push_str(&arg_list(&positionals));
    }
    if !options.is_empty() {
        text.push_str(&format!("**{}**\n\n", tr!("Opciones", "Options")));
        text.push_str(&arg_list(&options));
    }
    text.push_str(&after_help(command));
    // In the help's order: adding notes to a subcommand moves it to the end.
    let mut subcommands: Vec<&ClapCommand> = command
        .get_subcommands()
        .filter(|sub| !sub.is_hide_set() && sub.get_name() != "help")
        .collect();
    subcommands.sort_by_key(|sub| sub.get_display_order());
    if subcommands.is_empty() {
        return;
    }
    text.push_str(&format!("**{}**\n\n", tr!("Subcomandos", "Subcommands")));
    for sub in &subcommands {
        let title = sub.get_bin_name().unwrap_or(sub.get_name());
        text.push_str(&format!(
            "- [`{}`](#{}): {}\n",
            sub.get_name(),
            anchor(title),
            prose(&first_line(&about(sub)))
        ));
    }
    text.push('\n');
    let heading = "#".repeat(level.min(4));
    for sub in subcommands {
        let title = sub.get_bin_name().unwrap_or(sub.get_name());
        text.push_str(&format!("{heading} {title}\n\n"));
        section(sub, text, level + 1);
    }
}

/// The options every command repeats (`-C`, `-h`) are on the index page.
fn shown(arg: &Arg) -> bool {
    !arg.is_hide_set()
        && !arg.is_global_set()
        && !matches!(arg.get_id().as_str(), "help" | "version")
}

/// The heading id Starlight gives `hedy task accept`.
fn anchor(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or("").trim().to_owned()
}

fn usage_block(command: &ClapCommand) -> String {
    let usage = command.clone().render_usage().to_string();
    let lines: Vec<&str> = usage
        .lines()
        .map(|line| match line.split_once(": ") {
            Some((_, rest)) if !line.starts_with(' ') => rest,
            _ => line.trim(),
        })
        .filter(|line| !line.is_empty())
        .collect();
    format!("```sh\n{}\n```\n\n", lines.join("\n"))
}

fn arg_list(args: &[&Arg]) -> String {
    let mut text = String::new();
    for arg in args {
        let mut help = arg
            .get_long_help()
            .or(arg.get_help())
            .map(|h| h.to_string().trim().replace('\n', " "))
            .unwrap_or_default();
        if !help.is_empty() && !help.ends_with(['.', ':', '?']) {
            help.push('.');
        }
        let values: Vec<String> = arg
            .get_possible_values()
            .iter()
            .filter(|v| !v.is_hide_set())
            .map(|v| format!("`{}`", v.get_name()))
            .collect();
        if !values.is_empty() && !arg.is_hide_possible_values_set() {
            help.push_str(&format!(
                " {}: {}.",
                tr!("Valores posibles", "Possible values"),
                values.join(", ")
            ));
        }
        let defaults: Vec<String> = arg
            .get_default_values()
            .iter()
            .map(|v| format!("`{}`", v.to_string_lossy()))
            .collect();
        let flag = !arg.get_action().takes_values();
        if !defaults.is_empty() && !arg.is_hide_default_value_set() && !flag {
            help.push_str(&format!(
                " {}: {}.",
                tr!("Por defecto", "Default"),
                defaults.join(", ")
            ));
        }
        text.push_str(&format!("- `{}`: {}\n", spec(arg), prose(help.trim())));
    }
    text.push('\n');
    text
}

/// `[TASK]`, `<PATHS>...`, `-m, --message <MESSAGE>`.
fn spec(arg: &Arg) -> String {
    let names: Vec<String> = arg.get_value_names().map_or_else(
        || vec![arg.get_id().as_str().to_uppercase()],
        |names| names.iter().map(ToString::to_string).collect(),
    );
    if arg.is_positional() {
        let name = names.join(" ");
        let spec = if arg.is_required_set() {
            format!("<{name}>")
        } else {
            format!("[{name}]")
        };
        let many = arg.get_num_args().is_some_and(|n| n.max_values() > 1);
        return if many { format!("{spec}...") } else { spec };
    }
    let mut flags = Vec::new();
    if let Some(short) = arg.get_short() {
        flags.push(format!("-{short}"));
    }
    if let Some(long) = arg.get_long() {
        flags.push(format!("--{long}"));
    }
    let mut spec = flags.join(", ");
    if arg.get_action().takes_values() {
        for name in names {
            spec.push_str(&format!(" <{name}>"));
        }
    }
    spec
}

fn after_help(command: &ClapCommand) -> String {
    let text = command
        .get_after_long_help()
        .or(command.get_after_help())
        .map(|t| t.to_string())
        .unwrap_or_default();
    let text = text.trim_end();
    if text.is_empty() {
        String::new()
    } else {
        format!("```text\n{text}\n```\n\n")
    }
}

fn site_docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/src/content/docs")
}

/// The reference pages on disk, in both languages.
fn pages_on_disk(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for language in [Language::English, Language::Spanish] {
        let dir = reference_dir(language);
        let Ok(entries) = std::fs::read_dir(root.join(&dir)) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if Path::new(&name).extension().is_some_and(|e| e == "md") {
                found.push(dir.join(name));
            }
        }
    }
    found
}

#[test]
fn docs_reference_matches_the_help() {
    let pages = all_pages();
    let root = site_docs();
    if std::env::var_os("HEDY_UPDATE_DOCS").is_some() {
        for path in pages_on_disk(&root) {
            std::fs::remove_file(root.join(path)).expect("old page removed");
        }
        for (path, text) in &pages {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder made");
            std::fs::write(path, text).expect("page written");
        }
        return;
    }
    let mut stale: Vec<String> = pages
        .iter()
        .filter(|(path, text)| {
            std::fs::read_to_string(root.join(path)).ok().as_ref() != Some(*text)
        })
        .map(|(path, _)| path.display().to_string())
        .collect();
    stale.extend(
        pages_on_disk(&root)
            .into_iter()
            .filter(|path| !pages.contains_key(path))
            .map(|path| format!("{} (no such command)", path.display())),
    );
    assert!(
        stale.is_empty(),
        "the command reference differs from the help; run \
         `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`:\n{}",
        stale.join("\n")
    );
}

#[test]
fn docs_reference_is_plain_text_in_each_language() {
    let pages = all_pages();
    let task = |dir: &str| &pages[&PathBuf::from(format!("{dir}/task.md"))];
    assert!(pages.values().all(|text| !text.contains('\x1b')));
    let english = task("reference/cli");
    assert!(english.contains("## hedy task accept"));
    assert!(english.contains("- `-m, --message <MESSAGE>`:"));
    let spanish = task("es/reference/cli");
    assert!(spanish.contains("- `-m, --message <MENSAJE>`:"));
    assert!(spanish.contains("**Opciones**") && !spanish.contains("**Options**"));
}
