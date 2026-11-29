//! Single keys while a task is followed in a terminal: a line to write to
//! the agent while it works, Shift+Tab, Ctrl+G and one-key answers.
//!
//! A paste comes as one piece (bracketed paste, on while keys are read): its
//! lines stay in the line being written and Enter sends them as one message.
//!
//! The terminal leaves line mode (no echo, keys as they are typed) but keeps
//! its output processing and signals: what is printed reads as before and
//! Ctrl+C still arrives as an interrupt. Only when stdin and stdout are both
//! a terminal and not with `--json`; elsewhere questions are read by lines.
//! The terminal is restored when [`KeyMode`] is dropped, on a panic and
//! before Ctrl+C ends the command; a pager or an editor gets it back while
//! it runs ([`KeyMode::pause`]), and nothing reads keys meanwhile: keys are
//! only read on the command's own thread.

use std::io::IsTerminal;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// A key, as the follow loop and the menus understand it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Key {
    Char(char),
    /// A control key: `Ctrl('g')` is Ctrl+G.
    Ctrl(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    /// Shift+Tab.
    BackTab,
    Esc,
    /// Pasted text, in one piece.
    Paste(String),
}

fn key_of(event: &KeyEvent) -> Option<Key> {
    if !matches!(event.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return None;
    }
    let ctrl = event.modifiers.contains(KeyModifiers::CONTROL);
    Some(match event.code {
        KeyCode::Char(c) if ctrl => Key::Ctrl(c.to_ascii_lowercase()),
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Tab if event.modifiers.contains(KeyModifiers::SHIFT) => Key::BackTab,
        KeyCode::Esc => Key::Esc,
        _ => return None,
    })
}

/// The next key within `timeout`, if one was typed.
pub(crate) fn read_key(timeout: Duration) -> Option<Key> {
    if !event::poll(timeout).ok()? {
        return None;
    }
    match event::read().ok()? {
        Event::Key(key) => key_of(&key),
        Event::Paste(text) => Some(Key::Paste(text)),
        _ => None,
    }
}

/// Waits for a key (`None`: the terminal is gone).
pub(crate) fn wait_key() -> Option<Key> {
    loop {
        match event::read() {
            Ok(Event::Key(key)) => {
                if let Some(key) = key_of(&key) {
                    return Some(key);
                }
            }
            Ok(Event::Paste(text)) => return Some(Key::Paste(text)),
            Ok(_) => {}
            Err(_) => return None,
        }
    }
}

/// Columns of the terminal, as it says, else from `COLUMNS`.
pub(crate) fn columns() -> usize {
    crossterm::terminal::size()
        .map(|(cols, _)| usize::from(cols))
        .ok()
        .filter(|cols| *cols > 0)
        .unwrap_or_else(crate::flow_run::width)
}

#[cfg(unix)]
mod tty {
    use std::io::Write;
    use std::sync::{Mutex, Once};

    /// Bracketed paste on and off: the terminal marks what is pasted.
    const PASTE_ON: &str = "\x1b[?2004h";
    const PASTE_OFF: &str = "\x1b[?2004l";

    fn send(sequence: &str) {
        let mut out = std::io::stdout();
        let _ = out.write_all(sequence.as_bytes());
        let _ = out.flush();
    }

    /// The terminal as it was, to put back.
    static SAVED: Mutex<Option<libc::termios>> = Mutex::new(None);

    pub(super) fn enter() -> bool {
        // SAFETY: tcgetattr only writes into the termios given, on stdin.
        let mut original: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut original) } != 0 {
            return false;
        }
        if let Ok(mut saved) = SAVED.lock() {
            *saved = Some(original);
        }
        hook_panics();
        keys()
    }

    /// Keys as they are typed, without echo; output and signals as before.
    pub(super) fn keys() -> bool {
        let Some(mut raw) = SAVED.lock().ok().and_then(|s| *s) else {
            return false;
        };
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::IEXTEN);
        raw.c_iflag &= !libc::IXON;
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        // SAFETY: tcsetattr reads the termios given, on stdin.
        let done = unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw) == 0 };
        if done {
            send(PASTE_ON);
        }
        done
    }

    pub(super) fn restore() {
        if let Some(original) = SAVED.lock().ok().and_then(|s| *s) {
            send(PASTE_OFF);
            // SAFETY: as above, with the terminal's own settings.
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &original) };
        }
    }

    pub(super) fn forget() {
        if let Ok(mut saved) = SAVED.lock() {
            *saved = None;
        }
    }

    fn hook_panics() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            let before = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                restore();
                before(info);
            }));
        });
    }
}

/// The terminal reading single keys, while this lives.
pub(crate) struct KeyMode(());

impl KeyMode {
    /// `None`: no terminal on both sides, or one that cannot do it (then
    /// questions are read by lines, as before).
    pub(crate) fn enter() -> Option<Self> {
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return None;
        }
        #[cfg(unix)]
        {
            tty::enter().then_some(Self(()))
        }
        #[cfg(not(unix))]
        {
            None
        }
    }

    /// The terminal as it was until the pause is dropped: for a pager or an
    /// editor, which read the keyboard themselves.
    pub(crate) fn pause(&self) -> Pause {
        Self::pause_now()
    }

    /// [`KeyMode::pause`] where the guard is not at hand: nothing changes
    /// when the terminal does not read single keys.
    pub(crate) fn pause_now() -> Pause {
        restore();
        Pause(())
    }
}

impl Drop for KeyMode {
    fn drop(&mut self) {
        restore();
        #[cfg(unix)]
        tty::forget();
    }
}

/// Single keys again when dropped (none once the [`KeyMode`] is gone).
pub(crate) struct Pause(());

impl Drop for Pause {
    fn drop(&mut self) {
        #[cfg(unix)]
        tty::keys();
    }
}

/// Puts the terminal back as it was, if Hedy changed it (before the command
/// ends without unwinding, as Ctrl+C at a question does).
pub(crate) fn restore() {
    #[cfg(unix)]
    tty::restore();
}

/// A line being written, with its cursor.
#[derive(Debug, Default, Clone)]
pub(crate) struct InputLine {
    chars: Vec<char>,
    cursor: usize,
}

/// What a key did to the line.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    Same,
    Changed,
    /// Enter: the line, now emptied.
    Submit(String),
}

impl InputLine {
    pub(crate) fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub(crate) fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub(crate) fn clear(&mut self) {
        self.chars.clear();
        self.cursor = 0;
    }

    pub(crate) fn edit(&mut self, key: &Key) -> Edit {
        match key {
            Key::Char(c) if !c.is_control() => {
                self.chars.insert(self.cursor, *c);
                self.cursor += 1;
            }
            Key::Paste(text) => {
                // Lines end in `\n`; other control characters are dropped.
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                let pasted: Vec<char> = text
                    .trim_end_matches('\n')
                    .chars()
                    .filter(|c| *c == '\n' || !c.is_control())
                    .collect();
                if pasted.is_empty() {
                    return Edit::Same;
                }
                let count = pasted.len();
                self.chars.splice(self.cursor..self.cursor, pasted);
                self.cursor += count;
            }
            Key::Enter => {
                let text = self.text();
                self.clear();
                return Edit::Submit(text);
            }
            Key::Backspace | Key::Ctrl('h') if self.cursor > 0 => {
                self.cursor -= 1;
                self.chars.remove(self.cursor);
            }
            Key::Delete if self.cursor < self.chars.len() => {
                self.chars.remove(self.cursor);
            }
            Key::Left if self.cursor > 0 => self.cursor -= 1,
            Key::Right if self.cursor < self.chars.len() => self.cursor += 1,
            Key::Home | Key::Ctrl('a') => self.cursor = 0,
            Key::End | Key::Ctrl('e') => self.cursor = self.chars.len(),
            Key::Ctrl('u') | Key::Esc if !self.chars.is_empty() => self.clear(),
            Key::Ctrl('w') if self.cursor > 0 => {
                let mut start = self.cursor;
                while start > 0 && self.chars[start - 1] == ' ' {
                    start -= 1;
                }
                while start > 0 && self.chars[start - 1] != ' ' {
                    start -= 1;
                }
                self.chars.drain(start..self.cursor);
                self.cursor = start;
            }
            _ => return Edit::Same,
        }
        Edit::Changed
    }

    /// What fits in `width` columns around the cursor, and the cursor's
    /// column in it.
    pub(crate) fn view(&self, width: usize) -> (String, usize) {
        let width = width.max(1);
        let start = (self.cursor + 1).saturating_sub(width);
        // A pasted line break shows as ⏎: the line stays one line.
        let shown: String = self
            .chars
            .iter()
            .skip(start)
            .take(width)
            .map(|c| if *c == '\n' { '⏎' } else { *c })
            .collect();
        (shown, self.cursor - start)
    }
}

/// What the follow loop is waiting for from the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asking {
    /// Nothing: what is written goes to the agent's queue.
    Nothing,
    Permission,
    Plan,
    Approval,
}

/// What a key means for the followed task.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Typed {
    Nothing,
    /// The line changed: draw it again.
    Redraw,
    /// The answer to the question being asked, as if written and sent.
    Answer(String),
    /// Allow this request and the same kind for the rest of the task.
    AllowForTask,
    /// A message for the agent, at the end of its turn.
    Queue(String),
    /// The task's next permission mode.
    CycleMode,
    /// Write in the editor.
    Editor,
    /// Stop the task (Ctrl+C, Ctrl+D on an empty line).
    Stop,
}

pub(crate) fn on_key(key: &Key, asking: Asking, input: &mut InputLine) -> Typed {
    match key {
        Key::Ctrl('c') => return Typed::Stop,
        Key::Ctrl('d') if input.is_empty() => return Typed::Stop,
        Key::BackTab => return Typed::CycleMode,
        _ => {}
    }
    if asking == Asking::Permission {
        return match key {
            Key::Char('s' | 'S' | 'y' | 'Y') => Typed::Answer("s".into()),
            Key::Char('n' | 'N') | Key::Enter | Key::Esc => Typed::Answer("n".into()),
            Key::Char('t' | 'T' | 'a' | 'A') => Typed::AllowForTask,
            _ => Typed::Nothing,
        };
    }
    if *key == Key::Ctrl('g') {
        return Typed::Editor;
    }
    match input.edit(key) {
        Edit::Same => Typed::Nothing,
        Edit::Changed => Typed::Redraw,
        Edit::Submit(text) => match asking {
            Asking::Nothing if text.trim().is_empty() => Typed::Nothing,
            Asking::Nothing => Typed::Queue(text.trim().to_owned()),
            _ => Typed::Answer(text),
        },
    }
}

/// A menu's answer to a key.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    /// One of the options (lowercase).
    Option(char),
    /// Enter, with no default, or Esc: no choice.
    Leave,
    /// Ctrl+D: the input closed.
    Closed,
    /// A key that is not an option: ignored.
    Other,
}

/// `options` are lowercase; Enter picks `default`.
pub(crate) fn pick(key: &Key, options: &[char], default: Option<char>) -> Pick {
    match key {
        Key::Char(c) => {
            let c = c.to_lowercase().next().unwrap_or(*c);
            // The menus' letters in Spanish and English (s/y).
            let c = if c == 'y' && options.contains(&'s') {
                's'
            } else {
                c
            };
            if options.contains(&c) {
                Pick::Option(c)
            } else {
                Pick::Other
            }
        }
        Key::Enter => default.map_or(Pick::Leave, Pick::Option),
        Key::Esc => Pick::Leave,
        Key::Ctrl('d' | 'c') => Pick::Closed,
        _ => Pick::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(line: &mut InputLine, text: &str) {
        for c in text.chars() {
            line.edit(&Key::Char(c));
        }
    }

    #[test]
    fn the_line_edits_like_a_shell_and_enter_sends_it() {
        let mut line = InputLine::default();
        typed(&mut line, "hola mundo");
        assert_eq!(line.edit(&Key::Ctrl('w')), Edit::Changed);
        assert_eq!(line.text(), "hola ");
        line.edit(&Key::Backspace);
        line.edit(&Key::Home);
        typed(&mut line, "¡");
        line.edit(&Key::End);
        typed(&mut line, "!");
        assert_eq!(line.edit(&Key::Left), Edit::Changed);
        line.edit(&Key::Delete);
        assert_eq!(line.text(), "¡hola");
        assert_eq!(line.edit(&Key::Char('\u{7}')), Edit::Same);
        assert_eq!(line.edit(&Key::Enter), Edit::Submit("¡hola".into()));
        assert!(line.is_empty());
        typed(&mut line, "x");
        line.edit(&Key::Esc);
        assert!(line.is_empty());
        assert_eq!(line.edit(&Key::Backspace), Edit::Same);
    }

    #[test]
    fn a_paste_of_several_lines_is_one_message() {
        let mut line = InputLine::default();
        let asking = Asking::Nothing;
        typed(&mut line, "mira: ");
        let paste = Key::Paste("uno\r\ndos\x1b[31m\ntres\n".into());
        assert_eq!(on_key(&paste, asking, &mut line), Typed::Redraw);
        assert_eq!(line.view(40).0, "mira: uno⏎dos[31m⏎tres");
        assert_eq!(
            on_key(&Key::Enter, asking, &mut line),
            Typed::Queue("mira: uno\ndos[31m\ntres".into())
        );
        // Not an answer to a permission, and nothing to a menu.
        let mut line = InputLine::default();
        let paste = Key::Paste("s".into());
        assert_eq!(
            on_key(&paste, Asking::Permission, &mut line),
            Typed::Nothing
        );
        assert_eq!(pick(&paste, &['s'], None), Pick::Other);
        assert_eq!(line.edit(&Key::Paste("\n".into())), Edit::Same);
    }

    #[test]
    fn a_long_line_shows_the_part_around_the_cursor() {
        let mut line = InputLine::default();
        typed(&mut line, "abcdefghij");
        assert_eq!(line.view(4), ("hij".into(), 3));
        line.edit(&Key::Home);
        assert_eq!(line.view(4), ("abcd".into(), 0));
        assert_eq!(InputLine::default().view(10), (String::new(), 0));
    }

    #[test]
    fn while_it_works_what_is_written_is_queued() {
        let mut line = InputLine::default();
        let asking = Asking::Nothing;
        for c in "usa tabs".chars() {
            assert_eq!(on_key(&Key::Char(c), asking, &mut line), Typed::Redraw);
        }
        assert_eq!(
            on_key(&Key::Enter, asking, &mut line),
            Typed::Queue("usa tabs".into())
        );
        assert_eq!(on_key(&Key::Enter, asking, &mut line), Typed::Nothing);
        assert_eq!(on_key(&Key::BackTab, asking, &mut line), Typed::CycleMode);
        assert_eq!(on_key(&Key::Ctrl('g'), asking, &mut line), Typed::Editor);
        assert_eq!(on_key(&Key::Ctrl('d'), asking, &mut line), Typed::Stop);
        typed(&mut line, "x");
        // Ctrl+D on a written line is not a stop.
        assert_eq!(on_key(&Key::Ctrl('d'), asking, &mut line), Typed::Nothing);
        assert_eq!(on_key(&Key::Ctrl('c'), asking, &mut line), Typed::Stop);
    }

    #[test]
    fn a_permission_takes_one_key_and_enter_is_no() {
        let mut line = InputLine::default();
        let asking = Asking::Permission;
        let cases = [
            (Key::Char('s'), Typed::Answer("s".into())),
            (Key::Char('Y'), Typed::Answer("s".into())),
            (Key::Char('n'), Typed::Answer("n".into())),
            (Key::Enter, Typed::Answer("n".into())),
            (Key::Esc, Typed::Answer("n".into())),
            (Key::Char('t'), Typed::AllowForTask),
            (Key::Char('a'), Typed::AllowForTask),
            (Key::Char('x'), Typed::Nothing),
            (Key::Ctrl('g'), Typed::Nothing),
            (Key::BackTab, Typed::CycleMode),
        ];
        for (key, expected) in cases {
            assert_eq!(on_key(&key, asking, &mut line), expected, "{key:?}");
        }
        assert!(line.is_empty());
    }

    #[test]
    fn a_plan_is_approved_with_enter_or_corrected_by_writing() {
        let mut line = InputLine::default();
        let asking = Asking::Plan;
        assert_eq!(
            on_key(&Key::Enter, asking, &mut line),
            Typed::Answer(String::new())
        );
        typed(&mut line, "sin tests");
        assert_eq!(
            on_key(&Key::Enter, asking, &mut line),
            Typed::Answer("sin tests".into())
        );
        assert_eq!(on_key(&Key::Ctrl('g'), asking, &mut line), Typed::Editor);
    }

    #[test]
    fn menus_take_one_key_with_enter_as_the_default() {
        let options = ['d', 'a', 'c', 'q'];
        assert_eq!(
            pick(&Key::Char('D'), &options, Some('q')),
            Pick::Option('d')
        );
        assert_eq!(pick(&Key::Enter, &options, Some('q')), Pick::Option('q'));
        assert_eq!(pick(&Key::Enter, &options, None), Pick::Leave);
        assert_eq!(pick(&Key::Char('z'), &options, None), Pick::Other);
        assert_eq!(pick(&Key::Ctrl('d'), &options, None), Pick::Closed);
        assert_eq!(pick(&Key::Esc, &options, Some('q')), Pick::Leave);
        assert_eq!(pick(&Key::Char('y'), &['s', 'n'], None), Pick::Option('s'));
    }
}
