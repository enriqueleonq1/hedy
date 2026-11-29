//! A permission request as the terminal shows it: what the agent wants to
//! do (create, edit, run, read) and a short preview from the tool's payload:
//! the first lines of a new file, a small diff of an edit, the whole command.

use hedy_core::tr;
use serde_json::Value;

use crate::sync::hidden;
use crate::team::clean;

/// Lines of a new file or of each side of an edit shown.
const PREVIEW_LINES: usize = 8;
/// Characters of a preview line shown.
const LINE_CHARS: usize = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action {
    Create,
    Edit,
    Run,
    Read,
    /// Another tool, by its name.
    Use(String),
}

impl Action {
    /// The verb the question uses, in the user's language.
    pub(crate) fn verb(&self) -> String {
        match self {
            Self::Create => tr!("crear", "create"),
            Self::Edit => tr!("editar", "edit"),
            Self::Run => tr!("ejecutar", "run"),
            Self::Read => tr!("leer", "read"),
            Self::Use(tool) => tr!("usar {tool}", "use {tool}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Line {
    Added(String),
    Removed(String),
    Plain(String),
    /// This many more lines are not shown.
    More(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct View {
    pub action: Action,
    /// The file, the command or what the tool works on.
    pub target: String,
    pub lines: Vec<Line>,
}

/// A line of a file as shown: its indentation kept (tabs as four spaces),
/// with no control or hidden characters, cut when long.
fn shown(text: &str) -> String {
    let text: String = text
        .trim_end()
        .replace('\t', "    ")
        .chars()
        .filter(|c| !hidden(*c))
        .collect();
    if text.chars().count() > LINE_CHARS {
        let mut cut: String = text.chars().take(LINE_CHARS).collect();
        cut.push('…');
        cut
    } else {
        text
    }
}

/// Up to `max` of `text`'s lines made with `make`, then how many are left.
fn some_lines(text: &str, max: usize, make: fn(String) -> Line, out: &mut Vec<Line>) {
    let lines: Vec<&str> = text.lines().collect();
    out.extend(lines.iter().take(max).map(|l| make(shown(l))));
    if lines.len() > max {
        out.push(Line::More(lines.len() - max));
    }
}

fn str_at<'a>(input: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| input[*k].as_str())
}

/// The request's view. `exists` says whether a file the agent names is
/// already there (as given: absolute, or relative to the task's folder).
pub(crate) fn view(
    tool: &str,
    summary: &str,
    input: &Value,
    exists: impl Fn(&str) -> bool,
) -> View {
    let path = str_at(input, &["file_path", "path", "filePath"]);
    let target = |fallback: &str| {
        let summary = clean(summary);
        if summary.is_empty() {
            clean(fallback)
        } else {
            summary
        }
    };
    let command = match &input["command"] {
        Value::String(text) => Some(text.clone()),
        Value::Array(parts) => Some(
            parts
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" "),
        ),
        _ => None,
    };
    let lower = tool.to_lowercase();
    if let Some(command) = command.filter(|c| !c.trim().is_empty()) {
        // The whole command, line by line: what runs is what is read.
        let mut lines = command.lines();
        let first = clean(lines.next().unwrap_or(""));
        return View {
            action: Action::Run,
            target: first,
            lines: lines.map(|l| Line::Plain(clean(l))).collect(),
        };
    }
    let mut lines = Vec::new();
    if let (Some(old), Some(new)) = (
        str_at(input, &["old_string", "oldString"]),
        str_at(input, &["new_string", "newString"]),
    ) {
        some_lines(old, PREVIEW_LINES, Line::Removed, &mut lines);
        some_lines(new, PREVIEW_LINES, Line::Added, &mut lines);
        return View {
            action: Action::Edit,
            target: target(path.unwrap_or("")),
            lines,
        };
    }
    if let Some(edits) = input["edits"].as_array() {
        for edit in edits.iter().take(3) {
            if let (Some(old), Some(new)) =
                (edit["old_string"].as_str(), edit["new_string"].as_str())
            {
                some_lines(old, PREVIEW_LINES / 2, Line::Removed, &mut lines);
                some_lines(new, PREVIEW_LINES / 2, Line::Added, &mut lines);
            }
        }
        return View {
            action: Action::Edit,
            target: target(path.unwrap_or("")),
            lines,
        };
    }
    if let Some(content) = str_at(input, &["content", "contents"]) {
        let action = if path.is_some_and(&exists) {
            Action::Edit
        } else {
            Action::Create
        };
        some_lines(content, PREVIEW_LINES, Line::Added, &mut lines);
        return View {
            action,
            target: target(path.unwrap_or("")),
            lines,
        };
    }
    if let Some(patch) = str_at(input, &["patch", "diff"]) {
        let shown_lines: Vec<&str> = patch.lines().collect();
        for line in shown_lines.iter().take(PREVIEW_LINES * 2) {
            lines.push(match line.as_bytes().first() {
                Some(b'+') if !line.starts_with("+++") => Line::Added(shown(&line[1..])),
                Some(b'-') if !line.starts_with("---") => Line::Removed(shown(&line[1..])),
                _ => Line::Plain(shown(line)),
            });
        }
        if shown_lines.len() > PREVIEW_LINES * 2 {
            lines.push(Line::More(shown_lines.len() - PREVIEW_LINES * 2));
        }
        return View {
            action: Action::Edit,
            target: target(path.unwrap_or("")),
            lines,
        };
    }
    let action = match lower.as_str() {
        "write" | "edit" | "multiedit" | "notebookedit" | "apply_patch" | "patch" => {
            if lower == "write" && !path.is_some_and(&exists) {
                Action::Create
            } else {
                Action::Edit
            }
        }
        "read" | "glob" | "grep" | "ls" | "list" | "search" => Action::Read,
        "bash" | "execute" | "shell" | "exec" | "command" => Action::Run,
        _ => Action::Use(clean(tool)),
    };
    View {
        action,
        target: target(path.unwrap_or("")),
        lines,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_new_file_shows_its_first_lines() {
        let content = (1..=12).map(|n| format!("line {n}\n")).collect::<String>();
        let v = view(
            "Write",
            "hello.py",
            &json!({"file_path": "/w/hello.py", "content": content}),
            |_| false,
        );
        assert_eq!(v.action, Action::Create);
        assert_eq!(v.target, "hello.py");
        assert_eq!(v.lines.len(), PREVIEW_LINES + 1);
        assert_eq!(v.lines[0], Line::Added("line 1".into()));
        // Indentation stays; escape sequences do not.
        let w = view(
            "Write",
            "a.py",
            &json!({"file_path": "a.py", "content": "def f():\n\treturn 1\x1b[2J\n"}),
            |_| false,
        );
        assert_eq!(w.lines[1], Line::Added("    return 1[2J".into()));
        assert_eq!(v.lines[PREVIEW_LINES], Line::More(12 - PREVIEW_LINES));
        // The same file already there: an edit of the whole file.
        let v = view(
            "Write",
            "hello.py",
            &json!({"file_path": "/w/hello.py", "content": "x"}),
            |p| p == "/w/hello.py",
        );
        assert_eq!(v.action, Action::Edit);
    }

    #[test]
    fn an_edit_shows_what_goes_and_what_comes() {
        let v = view(
            "Edit",
            "src/a.rs",
            &json!({"file_path": "/w/src/a.rs", "old_string": "let a = 1;", "new_string": "let a = 2;\nlet b = 3;"}),
            |_| true,
        );
        assert_eq!(v.action, Action::Edit);
        assert_eq!(
            v.lines,
            vec![
                Line::Removed("let a = 1;".into()),
                Line::Added("let a = 2;".into()),
                Line::Added("let b = 3;".into()),
            ]
        );
    }

    #[test]
    fn a_command_is_shown_whole_and_cleaned() {
        let v = view(
            "Bash",
            "cargo test",
            &json!({"command": "cargo test \\\n  --all\x1b[31m"}),
            |_| false,
        );
        assert_eq!(v.action, Action::Run);
        assert_eq!(v.target, "cargo test \\");
        assert_eq!(v.lines.len(), 1);
        assert!(!format!("{:?}", v.lines).contains('\x1b'));
        let v = view("Bash", "", &json!({"command": ["ls", "-la"]}), |_| false);
        assert_eq!(v.target, "ls -la");
    }

    #[test]
    fn a_patch_and_other_tools_still_say_what_they_do() {
        let v = view(
            "apply_patch",
            "a.txt",
            &json!({"patch": "--- a\n+++ b\n-viejo\n+nuevo"}),
            |_| true,
        );
        assert_eq!(v.action, Action::Edit);
        assert!(v.lines.contains(&Line::Removed("viejo".into())));
        assert!(v.lines.contains(&Line::Added("nuevo".into())));
        // Codex names only the files: no preview, still an edit.
        let v = view(
            "Edit",
            "a.txt, b.txt",
            &json!({"file_path": "/w/a.txt", "paths": ["/w/a.txt", "/w/b.txt"]}),
            |_| true,
        );
        assert_eq!(
            (v.action, v.target, v.lines.len()),
            (Action::Edit, "a.txt, b.txt".into(), 0)
        );
        let v = view(
            "Read",
            "secret.txt",
            &json!({"file_path": "/w/secret.txt"}),
            |_| true,
        );
        assert_eq!(v.action, Action::Read);
        let v = view("mcp__github__create_issue", "issue", &json!({}), |_| false);
        assert_eq!(v.action, Action::Use("mcp__github__create_issue".into()));
    }
}
