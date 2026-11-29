//! What a task did, in a few facts: how it ended, its last words, the files
//! it changed and what it spent. For the end of `hedy do` and `hedy tasks`.

use super::{AppResult, Hedy};
use crate::domain::{AgentEvent, Credentials, Ending, TaskId, TaskMode, TaskStatus, UsageSample};

#[derive(Debug, Clone, PartialEq)]
pub struct TaskReport {
    /// How a project task in review got there; `None` for any other task.
    pub ending: Option<Ending>,
    /// The agent's last words: its end summary, or its last message.
    pub summary: Option<String>,
    /// Files its copy changed; `None` when it has no copy (or it is gone).
    pub files_changed: Option<usize>,
    /// Tokens of every phase. The cost only when an API key paid for it (a
    /// subscription's cost is the CLI's guess, not a bill).
    pub usage: UsageSample,
}

impl Hedy {
    pub fn task_report(&self, id: &TaskId) -> AppResult<TaskReport> {
        let task = self.task(id)?;
        let events = self.store.events(id)?;
        let files_changed = if task.workspace.is_some() && !task.status.is_closed() {
            self.task_diff(id).ok().map(|diff| diff.len())
        } else {
            None
        };
        let ending = (task.status == TaskStatus::Review && task.mode == TaskMode::Project)
            .then(|| Ending::of(&events, files_changed.unwrap_or(0)));
        let mut usage = self
            .store
            .usage_by_task(&task.project)?
            .into_iter()
            .find_map(|(task_id, usage)| (task_id == *id).then_some(usage))
            .unwrap_or_default();
        let paid = self
            .account(task.account.as_str())
            .is_ok_and(|a| matches!(a.credentials, Credentials::ApiKey));
        if !paid {
            usage.cost_usd = None;
        }
        Ok(TaskReport {
            ending,
            summary: last_words(&events),
            files_changed,
            usage,
        })
    }
}

/// The end summary of the agent's last turn, or else its last message.
fn last_words(events: &[AgentEvent]) -> Option<String> {
    events
        .iter()
        .rev()
        .find_map(|e| match e {
            AgentEvent::Finished { summary, .. } | AgentEvent::Message { text: summary } => {
                Some(summary.trim())
            }
            _ => None,
        })
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::NewTask;
    use crate::application::testing::Fixture;
    use crate::domain::diff::FileStatus;
    use crate::domain::{FileDiff, Task};

    fn start(f: &Fixture, account: &str) -> Task {
        f.fs.add_git_root("/code/agenda");
        f.hedy
            .use_account(&f.dir("/code/agenda"), account, None)
            .unwrap();
        f.hedy
            .start_task(NewTask {
                images: Vec::new(),
                project: f.dir("/code/agenda"),
                prompt: "Agrega recordatorios".into(),
                mode: TaskMode::Project,
                model: None,
                plan_first: false,
                permissions: None,
            })
            .unwrap()
    }

    fn change(path: &str) -> FileDiff {
        FileDiff {
            path: path.into(),
            old_path: None,
            status: FileStatus::Added,
            additions: 1,
            deletions: 0,
            binary: false,
            hunks: Vec::new(),
        }
    }

    fn usage() -> AgentEvent {
        AgentEvent::Usage(UsageSample {
            input_tokens: 1_000,
            output_tokens: 100,
            cost_usd: Some(0.5),
            ..UsageSample::default()
        })
    }

    #[test]
    fn a_finished_task_reports_its_changes_words_and_tokens() {
        let f = Fixture::new();
        f.add_claude("Personal");
        let task = start(&f, "personal");
        f.git.set_diff(vec![change("a.py"), change("b.py")]);
        f.agents.emit(AgentEvent::Message {
            text: "Leo el código.".into(),
        });
        f.agents.emit(usage());
        f.agents.emit(AgentEvent::Finished {
            ok: true,
            summary: "Agregué los recordatorios.".into(),
            duration_ms: None,
        });

        let report = f.hedy.task_report(&task.id).unwrap();
        assert_eq!(report.ending, Some(Ending::Changes));
        assert_eq!(
            report.summary.as_deref(),
            Some("Agregué los recordatorios.")
        );
        assert_eq!(report.files_changed, Some(2));
        assert_eq!(report.usage.total_tokens(), 1_100);
        // A subscription's cost is not a bill.
        assert_eq!(report.usage.cost_usd, None);
    }

    #[test]
    fn a_stopped_task_is_not_called_ready_and_an_api_key_shows_its_cost() {
        let f = Fixture::new();
        let kimi = f.add_kimi("Kimi");
        f.hedy.set_api_key("kimi", "sk").unwrap();
        let task = start(&f, kimi.id.as_str());
        f.agents.emit(AgentEvent::Message {
            text: "Empiezo.".into(),
        });
        f.agents.emit(usage());
        f.hedy.stop_task(&task.id).unwrap();

        let report = f.hedy.task_report(&task.id).unwrap();
        assert_eq!(report.ending, Some(Ending::Stopped { changes: false }));
        assert_eq!(report.summary.as_deref(), Some("Empiezo."));
        assert_eq!(report.files_changed, Some(0));
        assert_eq!(report.usage.cost_usd, Some(0.5));
    }
}
