//! Terminal colors from Hedy's palette (Tokyo Night). Disabled when stdout is
//! not a terminal or `NO_COLOR` is set. The palette's own colors need a
//! terminal that says it shows 24-bit color (`COLORTERM=truecolor`) on a dark
//! background; elsewhere the terminal's basic colors stand in (its theme
//! makes them readable) and muted text is dim, never a fixed light gray.

use std::fmt::Display;
use std::io::IsTerminal;
use std::path::Path;

use hedy_core::domain::Color;

pub const BLUE: Color = Color::rgb(0x7A, 0xA2, 0xF7);
pub const CYAN: Color = Color::rgb(0x7D, 0xCF, 0xFF);
pub const GREEN: Color = Color::rgb(0x9E, 0xCE, 0x6A);
pub const YELLOW: Color = Color::rgb(0xE0, 0xAF, 0x68);
pub const RED: Color = Color::rgb(0xF7, 0x76, 0x8E);
pub const MUTED: Color = Color::rgb(0x9A, 0xA5, 0xCE);
pub const FAINT: Color = Color::rgb(0x41, 0x48, 0x68);

/// Width of section rules, so the screen reads as one block.
const RULE_WIDTH: usize = 66;

#[derive(Debug, Clone, Copy)]
pub struct Style {
    enabled: bool,
    /// The palette's 24-bit colors; otherwise the terminal's basic ones.
    truecolor: bool,
}

impl Style {
    pub fn for_stdout() -> Self {
        Self::detect(std::io::stdout().is_terminal())
    }

    pub fn for_stderr() -> Self {
        Self::detect(std::io::stderr().is_terminal())
    }

    #[cfg(test)]
    pub fn plain() -> Self {
        Self {
            enabled: false,
            truecolor: false,
        }
    }

    #[cfg(test)]
    pub fn colored() -> Self {
        Self {
            enabled: true,
            truecolor: true,
        }
    }

    #[cfg(test)]
    pub fn basic() -> Self {
        Self {
            enabled: true,
            truecolor: false,
        }
    }

    /// Whether the palette's 24-bit colors are used (the blob needs them).
    pub fn truecolor(&self) -> bool {
        self.enabled && self.truecolor
    }

    /// Whether colors (and with them the blob, bars and spinner) are on.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    fn detect(is_terminal: bool) -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        Self {
            enabled: is_terminal && !no_color,
            truecolor: truecolor_terminal(),
        }
    }

    pub fn paint(&self, color: Color, text: impl Display) -> String {
        if !self.enabled {
            text.to_string()
        } else if self.truecolor {
            format!(
                "\x1b[38;2;{};{};{}m{text}\x1b[0m",
                color.r, color.g, color.b
            )
        } else {
            format!("\x1b[{}m{text}\x1b[0m", basic_code(color))
        }
    }

    pub fn bold(&self, text: impl Display) -> String {
        if self.enabled {
            format!("\x1b[1m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    /// Account color dot.
    pub fn chip(&self, color: Color) -> String {
        self.paint(color, "●")
    }

    pub fn ok(&self, text: impl Display) -> String {
        self.paint(GREEN, text)
    }

    pub fn warn(&self, text: impl Display) -> String {
        self.paint(YELLOW, text)
    }

    pub fn error(&self, text: impl Display) -> String {
        self.paint(RED, text)
    }

    pub fn accent(&self, text: impl Display) -> String {
        self.paint(BLUE, text)
    }

    /// Something to type: a command or a key.
    pub fn command(&self, text: impl Display) -> String {
        self.paint(CYAN, text)
    }

    /// A section title followed by a faint rule: `Cuentas ───────`.
    pub fn section(&self, title: &str) -> String {
        let rule = "─".repeat(RULE_WIDTH.saturating_sub(title.chars().count() + 1));
        format!("  {} {}", self.bold(title), self.paint(FAINT, rule))
    }

    /// A horizontal bar `fraction` (0–1) of `width` cells, in eighths of a cell.
    pub fn bar(&self, fraction: f64, width: usize) -> String {
        const EIGHTHS: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
        let eighths = (fraction.clamp(0.0, 1.0) * (width * 8) as f64).round() as usize;
        // Anything above zero gets at least a sliver.
        let eighths = if fraction > 0.0 { eighths.max(1) } else { 0 };
        let (full, rest) = (eighths / 8, eighths % 8);
        let filled = format!("{}{}", "█".repeat(full), EIGHTHS[rest]);
        let len = full + usize::from(rest > 0);
        format!(
            "{}{}",
            self.paint(BLUE, filled),
            " ".repeat(width.saturating_sub(len))
        )
    }

    pub fn muted(&self, text: impl Display) -> String {
        self.paint(MUTED, text)
    }
}

/// Whether the terminal shows 24-bit color on a dark background: it says so
/// in `COLORTERM` (or a `TERM` such as `xterm-direct`), and `COLORFGBG`, when
/// set, does not name a light background.
fn truecolor_terminal() -> bool {
    let var = |name: &str| std::env::var(name).unwrap_or_default().to_lowercase();
    let colorterm = var("COLORTERM");
    let term = var("TERM");
    let deep = matches!(colorterm.as_str(), "truecolor" | "24bit")
        || term.contains("truecolor")
        || term.contains("24bit")
        || term.ends_with("-direct");
    deep && !light_background(&var("COLORFGBG"))
}

/// `COLORFGBG` is `fg;bg` (sometimes `fg;default;bg`) with the basic color
/// numbers: a background of 7 or 9–15 is light.
fn light_background(colorfgbg: &str) -> bool {
    colorfgbg
        .rsplit(';')
        .next()
        .and_then(|bg| bg.trim().parse::<u8>().ok())
        .is_some_and(|bg| bg == 7 || (9..=15).contains(&bg))
}

/// The SGR code of `color` in the terminal's basic palette: the palette's
/// own colors by name, muted ones dim (readable on any background), any
/// other (an account's color) by its hue.
fn basic_code(color: Color) -> u8 {
    match color {
        BLUE => 34,
        CYAN => 36,
        GREEN => 32,
        YELLOW => 33,
        RED => 31,
        MUTED | FAINT => 2,
        other => hue_code(other),
    }
}

fn hue_code(color: Color) -> u8 {
    let (r, g, b) = (f32::from(color.r), f32::from(color.g), f32::from(color.b));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max == 0.0 || (max - min) / max < 0.2 {
        return 39; // grayish: the terminal's own text color
    }
    let delta = max - min;
    let hue = if max == r {
        60.0 * ((g - b) / delta)
    } else if max == g {
        60.0 * ((b - r) / delta) + 120.0
    } else {
        60.0 * ((r - g) / delta) + 240.0
    }
    .rem_euclid(360.0);
    match hue as u32 {
        0..20 | 340.. => 31,
        20..75 => 33,
        75..160 => 32,
        160..210 => 36,
        210..255 => 34,
        _ => 35,
    }
}

/// Colors for clap's help, from the same palette (or the terminal's basic
/// colors, as [`Style`]). clap turns them off by itself outside a terminal
/// or with `NO_COLOR`.
pub fn help_styles() -> clap::builder::Styles {
    use clap::builder::styling::{AnsiColor, Effects, RgbColor, Style as Ansi};
    let deep = truecolor_terminal();
    let color = |c: Color| {
        if deep {
            return Ansi::new().fg_color(Some(RgbColor(c.r, c.g, c.b).into()));
        }
        let basic = match basic_code(c) {
            31 => AnsiColor::Red,
            32 => AnsiColor::Green,
            33 => AnsiColor::Yellow,
            34 => AnsiColor::Blue,
            36 => AnsiColor::Cyan,
            _ => return Ansi::new().effects(Effects::DIMMED),
        };
        Ansi::new().fg_color(Some(basic.into()))
    };
    clap::builder::Styles::styled()
        .header(color(BLUE).bold())
        .usage(color(BLUE).bold())
        .literal(color(CYAN))
        .placeholder(color(MUTED))
        .valid(color(GREEN))
        .invalid(color(YELLOW))
        .error(color(RED).bold())
}

/// Shows paths under the home folder as `~/…`.
pub fn tilde(path: &Path) -> String {
    match std::env::var_os("HOME").map(std::path::PathBuf::from) {
        Some(home) if path.starts_with(&home) => {
            format!("~/{}", path.strip_prefix(&home).unwrap().display())
                .trim_end_matches('/')
                .to_owned()
        }
        _ => path.display().to_string(),
    }
}

/// Pads `text` to `width` visible characters (ANSI codes are not counted).
pub fn pad(text: &str, visible_len: usize, width: usize) -> String {
    format!("{text}{}", " ".repeat(width.saturating_sub(visible_len)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_fill_in_eighths_and_keep_their_width() {
        let s = Style::plain();
        assert_eq!(s.bar(1.0, 4), "████");
        assert_eq!(s.bar(0.5, 4), "██  ");
        assert_eq!(s.bar(0.0, 4), "    ");
        // Tiny but not zero: still visible.
        assert_eq!(s.bar(0.001, 4), "▏   ");
        assert_eq!(s.bar(0.53, 4), "██▏ ");
    }

    #[test]
    fn without_truecolor_the_basic_palette_stands_in_and_muted_is_dim() {
        let s = Style::basic();
        assert_eq!(s.ok("x"), "\x1b[32mx\x1b[0m");
        assert_eq!(s.accent("x"), "\x1b[34mx\x1b[0m");
        assert_eq!(s.muted("x"), "\x1b[2mx\x1b[0m");
        assert!(!s.truecolor());
        assert_eq!(
            Style::colored().muted("x"),
            "\x1b[38;2;154;165;206mx\x1b[0m"
        );
        // An account's colors, by their hue.
        assert_eq!(hue_code(Color::rgb(0x7A, 0xA2, 0xF7)), 34);
        assert_eq!(hue_code(Color::rgb(0xBB, 0x9A, 0xF7)), 35);
        assert_eq!(hue_code(Color::rgb(0xFF, 0x7A, 0xB6)), 35);
        assert_eq!(hue_code(Color::rgb(0xFF, 0x9E, 0x64)), 33);
        assert_eq!(hue_code(Color::rgb(0x73, 0xDA, 0xCA)), 36);
        assert_eq!(hue_code(Color::rgb(0xF7, 0x76, 0x8E)), 31);
        assert_eq!(hue_code(Color::rgb(0xC0, 0x7A, 0xF7)), 35);
        assert_eq!(hue_code(Color::rgb(0x80, 0x80, 0x80)), 39);
    }

    #[test]
    fn a_light_background_is_told_by_colorfgbg() {
        assert!(light_background("0;15"));
        assert!(light_background("0;default;7"));
        assert!(!light_background("15;0"));
        assert!(!light_background(""));
    }
}
