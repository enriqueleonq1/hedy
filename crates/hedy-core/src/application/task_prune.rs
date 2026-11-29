//! What finished tasks left behind in their projects: a copy
//! (`.hedy/worktrees/<id>`) or a `hedy/…` branch of a task that was
//! accepted, discarded or is gone from Hedy. Accepting and discarding
//! remove both; a crash, a folder in use or another Hedy may leave them.
//!
//! An open task's copy and branch are never touched, nor the branch an
//! accepted task was kept on (its pull request's). A branch of no known
//! task is deleted only when its work is already merged.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::{AppResult, Hedy};
use crate::domain::{Task, TaskId, TaskStatus};

const COPIES: &str = ".hedy/worktrees";
const BRANCH_PREFIX: &str = "hedy/";

/// Why something is a leftover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftoverReason {
    Accepted,
    Discarded,
    /// No task Hedy keeps owns it.
    Gone,
}

/// A task's copy, its branch, or both, to remove.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leftover {
    pub project: PathBuf,
    pub worktree: Option<PathBuf>,
    pub branch: Option<String>,
    pub task: Option<TaskId>,
    pub reason: LeftoverReason,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Leftovers {
    pub found: Vec<Leftover>,
    /// `hedy/…` branches of no known task with work not merged: never
    /// deleted for the user (project, branch).
    pub kept: Vec<(PathBuf, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pruned {
    pub removed: Vec<Leftover>,
    /// What could not be removed, and git's reason.
    pub failed: Vec<(Leftover, String)>,
    pub kept: Vec<(PathBuf, String)>,
}

/// The end a task's branch gets from its id (see `branch_name`).
fn id_suffix(id: &TaskId) -> String {
    let chars: Vec<char> = id.as_str().chars().collect();
    let start = chars.len().saturating_sub(6);
    format!("-{}", chars[start..].iter().collect::<String>())
}

impl Hedy {
    /// What finished tasks left in every project; nothing changes.
    pub fn task_leftovers(&self) -> AppResult<Leftovers> {
        let mut all = Leftovers::default();
        for project in self.projects()? {
            let tasks = self.tasks(&project.path)?;
            self.leftovers_in(&project.path, &tasks, &mut all);
        }
        Ok(all)
    }

    /// Removes what [`Hedy::task_leftovers`] finds.
    pub fn prune_task_leftovers(&self) -> AppResult<Pruned> {
        let Leftovers { found, kept } = self.task_leftovers()?;
        let mut pruned = Pruned {
            kept,
            ..Pruned::default()
        };
        for leftover in found {
            let repo = &leftover.project;
            let done = match (&leftover.worktree, &leftover.branch) {
                (Some(path), Some(branch)) => self.git.remove_worktree(repo, path, branch),
                (Some(path), None) => self.git.remove_detached_worktree(repo, path),
                (None, Some(branch)) => self.git.delete_branch(repo, branch),
                (None, None) => Ok(()),
            };
            match done {
                Ok(()) => pruned.removed.push(leftover),
                Err(e) => pruned.failed.push((leftover, e.to_string())),
            }
        }
        Ok(pruned)
    }

    fn leftovers_in(&self, repo: &Path, tasks: &[Task], all: &mut Leftovers) {
        let copies = repo.join(COPIES);
        // Never touched: open tasks' branches and the branches accepted
        // tasks were kept on.
        let protected: HashSet<&str> = tasks
            .iter()
            .filter(|t| !t.status.is_closed())
            .filter_map(|t| t.workspace.as_ref().map(|w| w.branch.as_str()))
            .chain(tasks.iter().filter_map(|t| {
                t.ship
                    .as_ref()
                    .filter(|s| s.kept)
                    .map(|s| s.branch.as_str())
            }))
            .collect();
        let reason = |task: &Task| match task.status {
            TaskStatus::Accepted => LeftoverReason::Accepted,
            _ => LeftoverReason::Discarded,
        };
        let mut seen: HashSet<String> = HashSet::new();
        // A branch of no known task goes only when its work is merged.
        let gone_branch = |branch: String, all: &mut Leftovers| -> Option<String> {
            if self.git.is_merged(repo, &branch).unwrap_or(false) {
                Some(branch)
            } else {
                all.kept.push((repo.to_owned(), branch));
                None
            }
        };

        for worktree in self.git.worktrees(repo).unwrap_or_default() {
            if worktree.path.parent() != Some(copies.as_path()) {
                continue;
            }
            let id = worktree
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let task = tasks.iter().find(|t| t.id.as_str() == id);
            if let Some(branch) = &worktree.branch {
                seen.insert(branch.clone());
            }
            if task.is_some_and(|t| !t.status.is_closed()) {
                continue;
            }
            let branch = worktree
                .branch
                .filter(|b| b.starts_with(BRANCH_PREFIX) && !protected.contains(b.as_str()));
            let (branch, reason) = match task {
                Some(task) => (branch, reason(task)),
                None => (
                    branch.and_then(|b| gone_branch(b, all)),
                    LeftoverReason::Gone,
                ),
            };
            all.found.push(Leftover {
                project: repo.to_owned(),
                worktree: Some(worktree.path),
                branch,
                task: task.map(|t| t.id.clone()),
                reason,
            });
        }

        for branch in self.git.branches(repo, BRANCH_PREFIX).unwrap_or_default() {
            if seen.contains(&branch) || protected.contains(branch.as_str()) {
                continue;
            }
            let owner = tasks
                .iter()
                .find(|t| t.workspace.as_ref().is_some_and(|w| w.branch == branch))
                .or_else(|| tasks.iter().find(|t| branch.ends_with(&id_suffix(&t.id))));
            let (branch, reason) = match owner {
                Some(task) if !task.status.is_closed() => continue,
                Some(task) => (Some(branch), reason(task)),
                None => (gone_branch(branch, all), LeftoverReason::Gone),
            };
            if branch.is_some() {
                all.found.push(Leftover {
                    project: repo.to_owned(),
                    worktree: None,
                    branch,
                    task: owner.map(|t| t.id.clone()),
                    reason,
                });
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
    use crate::domain::{Shipment, TaskMode};

    fn start(f: &Fixture, prompt: &str) -> Task {
        f.hedy
            .start_task(NewTask {
                images: Vec::new(),
                project: f.dir("/code/agenda"),
                prompt: prompt.into(),
                mode: TaskMode::Project,
                model: None,
                plan_first: false,
                permissions: None,
            })
            .unwrap()
    }

    fn with_status(f: &Fixture, task: &Task, status: TaskStatus) -> Task {
        let mut task = f.hedy.task(&task.id).unwrap();
        f.hedy.stop_task(&task.id).unwrap();
        task.status = status;
        f.store.save_task(&task).unwrap();
        task
    }

    fn copy_of(task: &Task) -> (String, String) {
        let ws = task.workspace.as_ref().unwrap();
        (ws.worktree.display().to_string(), ws.branch.clone())
    }

    #[test]
    fn only_what_closed_or_gone_tasks_left_is_removed() {
        let f = Fixture::new();
        f.add_claude("Personal");
        f.fs.add_git_root("/code/agenda");
        f.hedy
            .use_account(&f.dir("/code/agenda"), "personal", None)
            .unwrap();
        let open = start(&f, "Sigue abierta");
        let discarded = with_status(&f, &start(&f, "Descartada"), TaskStatus::Discarded);
        let accepted = with_status(&f, &start(&f, "Aceptada"), TaskStatus::Accepted);
        let mut kept = with_status(&f, &start(&f, "Para un PR"), TaskStatus::Accepted);
        kept.ship = Some(Shipment {
            branch: copy_of(&kept).1,
            kept: true,
            message: "feat: pr".into(),
            files: Vec::new(),
            pushed_to: None,
            pull_request: None,
        });
        f.store.save_task(&kept).unwrap();
        let repo = f.dir("/code/agenda");
        let gone = repo.join(".hedy/worktrees/t-gone").display().to_string();

        let (open_path, open_branch) = copy_of(&open);
        let (discarded_path, discarded_branch) = copy_of(&discarded);
        let (_, accepted_branch) = copy_of(&accepted);
        let (_, kept_branch) = copy_of(&kept);
        f.git.set_listed_worktrees(&[
            (repo.to_str().unwrap(), Some("main")),
            (&open_path, Some(&open_branch)),
            (&discarded_path, Some(&discarded_branch)),
            (&gone, Some("hedy/sin-tarea-t-gone")),
        ]);
        f.git.set_branches(&[
            &open_branch,
            &discarded_branch,
            &accepted_branch,
            &kept_branch,
            "hedy/sin-tarea-t-gone",
            "hedy/vieja-abc999",
            "hedy/sin-integrar-def888",
        ]);
        f.git.set_merged(&["hedy/vieja-abc999"]);

        let found = f.hedy.task_leftovers().unwrap();
        assert_eq!(found.found.len(), 4, "{found:#?}");
        assert_eq!(
            found.kept,
            vec![
                (repo.clone(), "hedy/sin-tarea-t-gone".to_owned()),
                (repo.clone(), "hedy/sin-integrar-def888".to_owned()),
            ]
        );
        let before = f.git.log().len();
        let pruned = f.hedy.prune_task_leftovers().unwrap();
        assert!(pruned.failed.is_empty());
        assert_eq!(pruned.removed.len(), 4);
        let log = f.git.log()[before..].to_vec();
        assert_eq!(
            log,
            vec![
                format!("remove {discarded_branch}"),
                format!("remove detached {gone}"),
                format!("delete {accepted_branch}"),
                "delete hedy/vieja-abc999".to_owned(),
            ]
        );
        // Open work, a kept branch and unmerged work of no task stay.
        let after = f.hedy.task_leftovers().unwrap();
        assert!(after.found.is_empty(), "{after:#?}");
        assert_eq!(after.kept.len(), 2);
        assert!(f.hedy.task(&open.id).unwrap().workspace.is_some());
    }
}
