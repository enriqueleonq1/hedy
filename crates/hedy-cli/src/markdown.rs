//! A plan's Markdown, readable in a terminal: headings in bold, bullets as
//! `•`, `code` and fenced blocks as commands, **bold** as bold, rules as a
//! faint line. Only what agents write in a plan; anything else stays as it
//! is. Without colors (a pipe, a file, `NO_COLOR`) the text is left as
//! written: Markdown already reads as plain text.

use crate::style::Style;

pub(crate) fn render(s: &Style, text: &str) -> String {
    if !s.enabled() {
        return text.to_owned();
    }
    let mut fenced = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            out.push(format!("    {}", s.command(line)));
            continue;
        }
        out.push(render_line(s, line));
    }
    out.join("\n")
}

fn render_line(s: &Style, line: &str) -> String {
    let indent = line.len() - line.trim_start().len();
    let (lead, rest) = line.split_at(indent);
    let hashes = rest.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hashes) && rest[hashes..].starts_with(' ') {
        return s.bold(s.accent(rest[hashes..].trim()));
    }
    if rest.len() >= 3 && rest.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) {
        let marks = rest.chars().filter(|c| !c.is_whitespace()).count();
        if marks >= 3 {
            return s.muted("─".repeat(40));
        }
    }
    for bullet in ["- ", "* ", "+ "] {
        if let Some(item) = rest.strip_prefix(bullet) {
            return format!("{lead}{} {}", s.accent("•"), inline(s, item));
        }
    }
    if let Some(quote) = rest.strip_prefix("> ") {
        return format!("{lead}{} {}", s.muted("│"), inline(s, quote));
    }
    format!("{lead}{}", inline(s, rest))
}

/// `code` and **bold** inside a line; an unmatched mark stays as it is.
fn inline(s: &Style, text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    loop {
        let code = rest.find('`');
        let bold = rest.find("**");
        let (at, mark) = match (code, bold) {
            (Some(c), Some(b)) if b < c => (b, "**"),
            (Some(c), _) => (c, "`"),
            (None, Some(b)) => (b, "**"),
            (None, None) => break,
        };
        let after = &rest[at + mark.len()..];
        let Some(end) = after.find(mark).filter(|end| *end > 0) else {
            break;
        };
        out.push_str(&rest[..at]);
        let inner = &after[..end];
        out.push_str(&if mark == "`" {
            s.command(inner)
        } else {
            s.bold(inner)
        });
        rest = &after[end + mark.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "## Plan\n1. Crear `hello.py` que **imprime** un saludo.\n- uno\n  * dos\n---\n```\npython3 hello.py\n```\nun ` suelto";

    #[test]
    fn without_colors_the_plan_stays_as_written() {
        assert_eq!(render(&Style::plain(), PLAN), PLAN);
    }

    #[test]
    fn headings_bullets_code_and_bold_are_drawn() {
        let s = Style::colored();
        let out = render(&s, PLAN);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], s.bold(s.accent("Plan")));
        assert_eq!(
            lines[1],
            format!(
                "1. Crear {} que {} un saludo.",
                s.command("hello.py"),
                s.bold("imprime")
            )
        );
        assert_eq!(lines[2], format!("{} uno", s.accent("•")));
        assert_eq!(lines[3], format!("  {} dos", s.accent("•")));
        assert_eq!(lines[4], s.muted("─".repeat(40)));
        assert_eq!(lines[5], format!("    {}", s.command("python3 hello.py")));
        assert_eq!(lines[6], "un ` suelto");
        assert_eq!(lines.len(), 7, "the fences are not shown");
    }
}
