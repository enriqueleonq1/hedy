//! A task's earlier turns, rebuilt from its stored events, for an agent that
//! keeps no session of its own: the API agent, when a task goes on from a new
//! process (`hedy do -c`, `hedy task say`, the app after a restart). Each turn
//! is what the user asked and what the agent answered, with a short note of
//! the files it changed and the commands it ran (never the raw tool calls).
//! Kept bounded: the most recent turns, within a budget of characters.

use serde::{Deserialize, Serialize};

use super::AgentEvent;
use crate::tr;

/// One earlier turn: the user's message and the agent's answer to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastTurn {
    pub user: String,
    pub assistant: String,
}

/// Turns kept at most, the most recent ones.
pub const HISTORY_TURNS: usize = 20;
/// Characters kept at most over all the turns kept.
pub const HISTORY_CHARS: usize = 40_000;
/// Characters of one message (the user's or the agent's) kept.
const MESSAGE_CHARS: usize = 6_000;
/// Files and commands named in a turn's note.
const NOTE_ITEMS: usize = 12;

#[derive(Default)]
struct Open {
    user: String,
    answer: Option<String>,
    last_message: Option<String>,
    plan: Option<String>,
    files: Vec<String>,
    commands: Vec<String>,
}

impl Open {
    fn close(self) -> Option<PastTurn> {
        let user = self.user.trim();
        if user.is_empty() {
            return None;
        }
        let mut assistant = self
            .answer
            .or(self.last_message)
            .or(self.plan)
            .map(|text| cut(text.trim(), MESSAGE_CHARS))
            .unwrap_or_default();
        let mut note = Vec::new();
        if !self.files.is_empty() {
            let files = listed(&self.files);
            note.push(tr!(
                "archivos que cambió: {files}",
                "files it changed: {files}"
            ));
        }
        if !self.commands.is_empty() {
            let commands = listed(
                &self
                    .commands
                    .iter()
                    .map(|c| format!("`{}`", cut(c, 200)))
                    .collect::<Vec<_>>(),
            );
            note.push(tr!(
                "comandos que corrió: {commands}",
                "commands it ran: {commands}"
            ));
        }
        if !note.is_empty() {
            if !assistant.is_empty() {
                assistant.push_str("\n\n");
            }
            assistant.push_str(&format!("[{}]", note.join("; ")));
        }
        if assistant.is_empty() {
            assistant = tr!(
                "(Sin respuesta: el turno se detuvo antes.)",
                "(No answer: the turn stopped before.)"
            );
        }
        Some(PastTurn {
            user: cut(user, MESSAGE_CHARS),
            assistant,
        })
    }
}

/// The first `NOTE_ITEMS` items, comma-separated, and how many more.
fn listed(items: &[String]) -> String {
    let mut text = items
        .iter()
        .take(NOTE_ITEMS)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() > NOTE_ITEMS {
        let more = items.len() - NOTE_ITEMS;
        text.push_str(&tr!(" y {more} más", " and {more} more"));
    }
    text
}

/// `text` cut to `max` characters, saying so.
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut kept: String = text.chars().take(max).collect();
    kept.push_str(" […]");
    kept
}

fn chars(turn: &PastTurn) -> usize {
    turn.user.chars().count() + turn.assistant.chars().count()
}

/// The task's turns before `prompt`, the message about to be sent: its own
/// turn, already stored with nothing after it, is left out. Bounded by
/// [`HISTORY_TURNS`] and [`HISTORY_CHARS`], dropping the oldest first.
pub fn past_turns(events: &[AgentEvent], prompt: &str) -> Vec<PastTurn> {
    let mut turns: Vec<PastTurn> = Vec::new();
    let mut open: Option<Open> = None;
    // Whether anything of the agent's followed the latest user message.
    let mut answered = false;
    for event in events {
        match event {
            AgentEvent::UserMessage { text, .. } => {
                turns.extend(open.take().and_then(Open::close));
                open = Some(Open {
                    user: text.clone(),
                    ..Open::default()
                });
                answered = false;
            }
            AgentEvent::Message { text } if !text.trim().is_empty() => {
                if let Some(open) = open.as_mut() {
                    open.last_message = Some(text.clone());
                    answered = true;
                }
            }
            AgentEvent::Plan { text, .. } if !text.trim().is_empty() => {
                if let Some(open) = open.as_mut() {
                    open.plan = Some(text.clone());
                    answered = true;
                }
            }
            AgentEvent::Finished { ok, summary, .. } => {
                if let Some(open) = open.as_mut() {
                    if *ok && !summary.trim().is_empty() {
                        open.answer = Some(summary.clone());
                    }
                    answered = true;
                }
            }
            AgentEvent::FileEdited { path } => {
                if let Some(open) = open.as_mut() {
                    if !open.files.contains(path) {
                        open.files.push(path.clone());
                    }
                    answered = true;
                }
            }
            AgentEvent::CommandRun { command, .. } => {
                if let Some(open) = open.as_mut() {
                    open.commands.push(command.clone());
                    answered = true;
                }
            }
            _ => {}
        }
    }
    if let Some(last) = open {
        let current = !answered
            && !last.user.trim().is_empty()
            && prompt.trim().starts_with(last.user.trim());
        if !current {
            turns.extend(last.close());
        }
    }
    let mut start = turns.len().saturating_sub(HISTORY_TURNS);
    while start + 1 < turns.len() && turns[start..].iter().map(chars).sum::<usize>() > HISTORY_CHARS
    {
        start += 1;
    }
    turns.split_off(start)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finished(summary: &str) -> AgentEvent {
        AgentEvent::Finished {
            ok: true,
            summary: summary.into(),
            duration_ms: None,
        }
    }

    #[test]
    fn turns_carry_the_answer_and_a_note_of_files_and_commands() {
        let events = vec![
            AgentEvent::user("crea hello.py"),
            AgentEvent::SessionStarted {
                session_id: "api-1".into(),
                model: "glm".into(),
            },
            AgentEvent::Message {
                text: "Miro el proyecto.".into(),
            },
            AgentEvent::ToolUsed {
                tool: "read".into(),
                summary: "README.md".into(),
            },
            AgentEvent::FileEdited {
                path: "hello.py".into(),
            },
            AgentEvent::FileEdited {
                path: "hello.py".into(),
            },
            AgentEvent::CommandRun {
                command: "python3 hello.py".into(),
                tests: false,
            },
            finished("Listo: creé hello.py."),
            AgentEvent::user("y ahora adios.py"),
        ];
        let turns = past_turns(&events, "y ahora adios.py");
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user, "crea hello.py");
        assert!(turns[0].assistant.starts_with("Listo: creé hello.py."));
        // Edited twice, named once in the note; the command as it ran.
        assert!(turns[0].assistant.contains(": hello.py; "));
        assert!(turns[0].assistant.ends_with("`python3 hello.py`]"));
        assert_eq!(turns[0].assistant.matches("hello.py").count(), 3);
        assert!(!turns[0].assistant.contains("README"));
    }

    #[test]
    fn the_message_about_to_go_stays_out_but_an_answered_one_stays() {
        let events = vec![AgentEvent::user("hola"), finished("Hola.")];
        // A new message that is not stored yet: every stored turn goes.
        assert_eq!(past_turns(&events, "otra cosa").len(), 1);
        // The same words asked again after an answer are a past turn too.
        assert_eq!(past_turns(&events, "hola").len(), 1);
        // A stopped turn with nothing said still tells what was asked.
        let stopped = vec![AgentEvent::user("hola"), AgentEvent::user("sigue")];
        let turns = past_turns(&stopped, "sigue");
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user, "hola");
        assert!(turns[0].assistant.starts_with('('));
    }

    #[test]
    fn only_the_latest_turns_within_the_budget_are_kept() {
        let mut events = Vec::new();
        for n in 0..30 {
            events.push(AgentEvent::user(format!("pregunta {n}")));
            events.push(finished(&format!("respuesta {n}")));
        }
        let turns = past_turns(&events, "nueva");
        assert_eq!(turns.len(), HISTORY_TURNS);
        assert_eq!(turns[0].user, "pregunta 10");
        assert_eq!(turns.last().unwrap().user, "pregunta 29");

        let long = "x".repeat(MESSAGE_CHARS * 2);
        let mut events = Vec::new();
        for _ in 0..10 {
            events.push(AgentEvent::user(long.clone()));
            events.push(finished(&long));
        }
        let turns = past_turns(&events, "nueva");
        let total: usize = turns.iter().map(chars).sum();
        assert!(total <= HISTORY_CHARS, "{total}");
        assert!(!turns.is_empty());
        assert!(turns[0].user.ends_with("[…]"));
    }

    #[test]
    fn a_plan_is_the_answer_of_a_turn_that_only_planned() {
        let events = vec![
            AgentEvent::user("hazlo"),
            AgentEvent::Plan {
                text: "1. Crear a.py".into(),
                request_id: None,
            },
        ];
        let turns = past_turns(&events, "otra");
        assert_eq!(turns[0].assistant, "1. Crear a.py");
    }
}
