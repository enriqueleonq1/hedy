//! Taking back part of a task's change in its copy, from the review: one
//! hunk or a whole file goes back to how it is on the base branch. What is
//! left is what accepting merges.

use super::{AppError, AppResult, Hedy};
use crate::domain::diff::FileStatus;
use crate::domain::{FileDiff, TaskId};

impl Hedy {
    /// Takes back `path`'s change in task `id`'s copy: one hunk (`hunk`, its
    /// `@@` header) or, without one, the whole file. Refused while the agent
    /// works on the copy. Returns the task's diff as it is now.
    pub fn revert_task_change(
        &self,
        id: &TaskId,
        path: &str,
        hunk: Option<&str>,
    ) -> AppResult<Vec<FileDiff>> {
        let task = self.task(id)?;
        if task.status.is_closed() {
            return Err(AppError::TaskClosed(id.clone()));
        }
        if self.turn_in_progress(&task) {
            return Err(AppError::CopyBusy(id.clone()));
        }
        let ws = Self::workspace(&task)?;
        let base = self.task_base(ws);
        let diff = self.git.diff(&ws.worktree, &base)?;
        let gone = || AppError::ChangeGone(path.to_owned());
        let file = diff.iter().find(|f| f.path == path).ok_or_else(gone)?;
        match hunk {
            // A new or deleted file is one hunk: taking it back is the file.
            Some(header) if file.status == FileStatus::Modified && !file.binary => {
                if !file.hunks.iter().any(|h| h.header == header) {
                    return Err(gone());
                }
                self.git.revert_hunk(&ws.worktree, &base, path, header)?;
            }
            Some(_) if file.status == FileStatus::Renamed => {
                return Err(AppError::HunkInRename(path.to_owned()));
            }
            _ => self
                .git
                .revert_file(&ws.worktree, &base, path, file.old_path.as_deref())?,
        }
        Ok(self.git.diff(&ws.worktree, &base)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::NewTask;
    use crate::application::testing::Fixture;
    use crate::domain::diff::{DiffLine, Hunk, LineKind};
    use crate::domain::{Task, TaskMode};

    fn hunk(header: &str) -> Hunk {
        Hunk {
            header: header.into(),
            lines: vec![DiffLine {
                kind: LineKind::Added,
                old_line: None,
                new_line: Some(3),
                text: "x".into(),
            }],
        }
    }

    fn file(path: &str, status: FileStatus, hunks: Vec<Hunk>) -> FileDiff {
        FileDiff {
            path: path.into(),
            old_path: (status == FileStatus::Renamed).then(|| "old.py".into()),
            status,
            additions: 1,
            deletions: 0,
            binary: false,
            hunks,
        }
    }

    fn task(f: &Fixture) -> Task {
        f.add_claude("Personal");
        f.fs.add_git_root("/code/shop");
        f.hedy
            .use_account(&f.dir("/code/shop"), "personal", None)
            .unwrap();
        let task = f
            .hedy
            .start_task(NewTask {
                images: Vec::new(),
                project: f.dir("/code/shop"),
                prompt: "Arregla el IVA".into(),
                mode: TaskMode::Project,
                model: None,
                plan_first: false,
                permissions: None,
            })
            .unwrap();
        f.hedy.stop_task(&task.id).unwrap();
        task
    }

    #[test]
    fn one_hunk_or_a_whole_file_goes_back_and_the_rest_stays() {
        let f = Fixture::new();
        let task = task(&f);
        f.git.set_diff(vec![
            file(
                "tax.py",
                FileStatus::Modified,
                vec![hunk("@@ -1 +1 @@"), hunk("@@ -9 +9 @@")],
            ),
            file("new.py", FileStatus::Added, vec![hunk("@@ -0,0 +1 @@")]),
        ]);

        let left = f
            .hedy
            .revert_task_change(&task.id, "tax.py", Some("@@ -1 +1 @@"))
            .unwrap();
        assert_eq!(left[0].hunks.len(), 1);
        assert_eq!(left[0].hunks[0].header, "@@ -9 +9 @@");
        // A new file's only hunk takes the file back.
        let left = f
            .hedy
            .revert_task_change(&task.id, "new.py", Some("@@ -0,0 +1 @@"))
            .unwrap();
        assert!(left.iter().all(|f| f.path != "new.py"));
        assert!(
            f.git
                .log()
                .iter()
                .any(|l| l.starts_with("revert new.py to"))
        );
    }

    #[test]
    fn a_change_no_longer_there_a_renamed_hunk_or_a_busy_copy_are_refused() {
        let f = Fixture::new();
        let task = task(&f);
        f.git.set_diff(vec![file(
            "moved.py",
            FileStatus::Renamed,
            vec![hunk("@@ -1 +1 @@")],
        )]);
        let refused = |path: &str, hunk: Option<&str>| {
            f.hedy.revert_task_change(&task.id, path, hunk).unwrap_err()
        };
        assert_eq!(
            refused("tax.py", None),
            AppError::ChangeGone("tax.py".into())
        );
        assert_eq!(
            refused("moved.py", Some("@@ -1 +1 @@")),
            AppError::HunkInRename("moved.py".into())
        );
        f.git.set_diff(vec![file(
            "tax.py",
            FileStatus::Modified,
            vec![hunk("@@ -1 +1 @@")],
        )]);
        assert_eq!(
            refused("tax.py", Some("@@ -5 +5 @@")),
            AppError::ChangeGone("tax.py".into())
        );
        // The whole renamed file can go back.
        f.git.set_diff(vec![file(
            "moved.py",
            FileStatus::Renamed,
            vec![hunk("@@ -1 +1 @@")],
        )]);
        assert!(
            f.hedy
                .revert_task_change(&task.id, "moved.py", None)
                .is_ok()
        );
    }
}
