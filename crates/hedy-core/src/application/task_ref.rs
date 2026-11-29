//! Tasks named the short way, for the terminal: `last`, the end of an id
//! (as `hedy tasks` shows it, and as in the task's branch), or the full id.

use std::path::Path;

use super::{AppError, AppResult, Hedy};
use crate::domain::task::short_id;
use crate::domain::{Task, TaskId};

/// The reference to the newest task.
pub const LAST_TASK: &str = "last";

impl Hedy {
    /// Every task Hedy keeps, newest first.
    fn every_task(&self) -> AppResult<Vec<Task>> {
        Ok(self.store.recent_tasks(0)?)
    }

    /// The short id of each task in `ids`, in the same order (see
    /// [`short_id`]): unique among every task Hedy keeps.
    pub fn short_task_ids(&self, ids: &[&TaskId]) -> AppResult<Vec<String>> {
        let all: Vec<TaskId> = self.every_task()?.into_iter().map(|t| t.id).collect();
        Ok(ids.iter().map(|id| short_id(id, &all)).collect())
    }

    /// One task's short id; its full id if the store cannot be read.
    pub fn short_task_id(&self, id: &TaskId) -> String {
        self.short_task_ids(&[id])
            .ok()
            .and_then(|mut ids| ids.pop())
            .unwrap_or_else(|| id.to_string())
    }

    /// The task `reference` names: `last` (the newest of `project`, or of
    /// every project when `None`), a full id, or the end of one (a short id).
    pub fn find_task(&self, reference: &str, project: Option<&Path>) -> AppResult<Task> {
        let reference = reference.trim();
        let tasks = self.every_task()?;
        if reference.is_empty() || reference.eq_ignore_ascii_case(LAST_TASK) {
            let project = match project {
                Some(path) => Some(self.fs.canonicalize(path)?),
                None => None,
            };
            return tasks
                .into_iter()
                .filter(|t| project.as_ref().is_none_or(|p| t.project == *p))
                .max_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)))
                .ok_or(AppError::NoTaskYet {
                    in_project: project.is_some(),
                });
        }
        if let Some(task) = tasks.iter().find(|t| t.id.as_str() == reference) {
            return Ok(task.clone());
        }
        let matching: Vec<&Task> = tasks
            .iter()
            .filter(|t| t.id.as_str().ends_with(reference))
            .collect();
        match matching.as_slice() {
            [task] => Ok((*task).clone()),
            [] => Err(AppError::TaskNotFound(TaskId::new(reference))),
            many => {
                let all: Vec<TaskId> = tasks.iter().map(|t| t.id.clone()).collect();
                let mut candidates: Vec<String> =
                    many.iter().map(|t| short_id(&t.id, &all)).collect();
                candidates.sort();
                Err(AppError::TaskAmbiguous {
                    reference: reference.to_owned(),
                    candidates,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::NewTask;
    use crate::application::ports::TaskRepository;
    use crate::application::testing::Fixture;
    use crate::domain::{TaskMode, TaskStatus};

    /// A task stored as it is, with its own id, project and start time.
    fn task(f: &Fixture, id: &str, project: &str, created_at: i64) -> Task {
        f.fs.add_git_root(project);
        f.hedy
            .use_account(&f.dir(project), "personal", None)
            .unwrap();
        let mut task = f
            .hedy
            .start_task(NewTask {
                images: Vec::new(),
                project: f.dir(project),
                prompt: "Algo".into(),
                mode: TaskMode::Ask,
                model: None,
                plan_first: false,
                permissions: None,
            })
            .unwrap();
        f.store.delete_task(&task.id).ok();
        task.id = TaskId::new(id);
        task.created_at = created_at;
        task.status = TaskStatus::Review;
        f.store.save_task(&task).unwrap();
        task
    }

    #[test]
    fn last_is_the_newest_task_of_the_project_or_of_all() {
        let f = Fixture::new();
        f.add_claude("Personal");
        task(&f, "t100aaaa00", "/code/agenda", 10);
        task(&f, "t100bbbb00", "/code/agenda", 20);
        task(&f, "t100cccc00", "/code/tienda", 30);

        let here = f.dir("/code/agenda");
        assert_eq!(
            f.hedy.find_task("last", Some(&here)).unwrap().id.as_str(),
            "t100bbbb00"
        );
        assert_eq!(
            f.hedy.find_task("last", None).unwrap().id.as_str(),
            "t100cccc00"
        );
        f.fs.add_git_root("/code/vacio");
        assert!(matches!(
            f.hedy.find_task("last", Some(&f.dir("/code/vacio"))),
            Err(AppError::NoTaskYet { in_project: true })
        ));
    }

    #[test]
    fn a_task_is_found_by_its_full_or_short_id_and_never_guessed() {
        let f = Fixture::new();
        f.add_claude("Personal");
        task(&f, "t100aaaa00", "/code/agenda", 10);
        task(&f, "t100baaa00", "/code/agenda", 20);
        task(&f, "t100cccc01", "/code/agenda", 30);

        assert_eq!(
            f.hedy.find_task("cccc01", None).unwrap().id.as_str(),
            "t100cccc01"
        );
        assert_eq!(
            f.hedy.find_task("t100aaaa00", None).unwrap().id.as_str(),
            "t100aaaa00"
        );
        match f.hedy.find_task("aaa00", None) {
            Err(AppError::TaskAmbiguous { candidates, .. }) => {
                assert_eq!(candidates, vec!["aaaa00".to_owned(), "baaa00".to_owned()]);
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            f.hedy.find_task("zzzz", None),
            Err(AppError::TaskNotFound(_))
        ));
        let ids = [TaskId::new("t100cccc01"), TaskId::new("t100aaaa00")];
        assert_eq!(
            f.hedy.short_task_ids(&[&ids[0], &ids[1]]).unwrap(),
            vec!["cccc01".to_owned(), "aaaa00".to_owned()]
        );
    }
}
