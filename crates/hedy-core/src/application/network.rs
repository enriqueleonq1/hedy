//! Accounts that may only work through a VPN (docs/decisions.md §63). Hedy
//! never runs or configures a VPN: it asks the system before each start,
//! each message and each API request, and stops what would leave without one.

use super::{AppError, AppResult, Hedy};
use crate::domain::network::VpnState;
use crate::domain::{Account, AccountId, AgentEvent, Task, TaskId};

/// Internal state, not a user setting: the account works only with a VPN.
fn vpn_key(id: &AccountId) -> String {
    format!("account.{id}.vpn")
}

impl Hedy {
    /// Whether this account works only with a VPN.
    pub fn account_needs_vpn(&self, account: &Account) -> AppResult<bool> {
        Ok(self.store.get_setting(&vpn_key(&account.id))?.as_deref() == Some("on"))
    }

    /// Marks (or unmarks) an account as working only with a VPN.
    pub fn set_account_vpn(&self, id: &str, on: bool) -> AppResult<Account> {
        let account = self.account(id)?;
        self.store
            .set_setting(&vpn_key(&account.id), on.then_some("on"))?;
        Ok(account)
    }

    /// What the system says right now.
    pub fn vpn_state(&self) -> VpnState {
        self.network.vpn()
    }

    /// Whether any account asks for a VPN, so screens show its state.
    pub fn any_account_needs_vpn(&self) -> AppResult<bool> {
        for account in self.accounts()? {
            if self.account_needs_vpn(&account)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The first of `accounts` that asks for a VPN.
    pub(super) fn vpn_asked_by<'a>(
        &self,
        accounts: &[&'a Account],
    ) -> AppResult<Option<&'a Account>> {
        for account in accounts {
            if self.account_needs_vpn(account)? {
                return Ok(Some(account));
            }
        }
        Ok(None)
    }

    /// Fails unless a VPN is up when any of `accounts` asks for one.
    pub(super) fn ensure_vpn(&self, accounts: &[&Account]) -> AppResult<()> {
        match self.vpn_asked_by(accounts)? {
            Some(account) if !self.vpn_state().active => Err(AppError::VpnRequired {
                account: account.name.clone(),
            }),
            _ => Ok(()),
        }
    }

    /// The account of a task that asks for a VPN: its own or any step's.
    /// One is enough for the whole task (Claude plans, DeepSeek implements:
    /// Claude's step waits for the VPN too).
    pub(super) fn task_vpn_account(&self, task: &Task) -> AppResult<Option<Account>> {
        let accounts = self.accounts()?;
        let mut ids: Vec<&AccountId> = vec![&task.account];
        ids.extend(task.stages.iter().map(|s| &s.account));
        let involved: Vec<&Account> = accounts.iter().filter(|a| ids.contains(&&a.id)).collect();
        Ok(self.vpn_asked_by(&involved)?.cloned())
    }

    /// Fails unless a VPN is up when the task needs one.
    pub(super) fn ensure_task_vpn(&self, task: &Task) -> AppResult<()> {
        match self.task_vpn_account(task)? {
            Some(account) if !self.vpn_state().active => Err(AppError::VpnRequired {
                account: account.name,
            }),
            _ => Ok(()),
        }
    }

    /// Stops the running tasks that need a VPN when there is none, each with
    /// a [`AgentEvent::VpnLost`]. The app calls it every few seconds: an
    /// agent's own CLI makes its calls itself, so this is how one is stopped
    /// mid-turn (API agents check before every request anyway). Returns the
    /// tasks it stopped.
    pub fn enforce_vpn(&self) -> AppResult<Vec<TaskId>> {
        let running: Vec<TaskId> = self.live.lock().unwrap().keys().cloned().collect();
        if running.is_empty() || !self.any_account_needs_vpn()? || self.vpn_state().active {
            return Ok(Vec::new());
        }
        let mut stopped = Vec::new();
        for id in running {
            let Ok(task) = self.task(&id) else { continue };
            if let Some(account) = self.task_vpn_account(&task)? {
                self.record(
                    &id,
                    AgentEvent::VpnLost {
                        account: account.name,
                    },
                )?;
                self.stop_task(&id)?;
                stopped.push(id);
            }
        }
        Ok(stopped)
    }

    pub(super) fn forget_account_vpn(&self, id: &AccountId) -> AppResult<()> {
        Ok(self.store.set_setting(&vpn_key(id), None)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::NewTask;
    use crate::application::ports::AgentBackend;
    use crate::application::testing::Fixture;
    use crate::domain::{Assignment, Phase, PhasePlan, Provider, TaskMode};

    fn new_task(f: &Fixture, project: &str) -> NewTask {
        NewTask {
            images: Vec::new(),
            project: f.dir(project),
            prompt: "Recordatorios".into(),
            mode: TaskMode::Project,
            model: None,
            plan_first: false,
            permissions: None,
        }
    }

    fn deepseek(f: &Fixture) -> Account {
        let account = f.add("DeepSeek", Provider::DeepSeek, true);
        f.hedy.set_api_key("deepseek", "sk-d").unwrap();
        f.hedy.set_account_vpn("deepseek", true).unwrap();
        account
    }

    #[test]
    fn an_account_marked_for_a_vpn_never_starts_without_one() {
        let f = Fixture::new();
        let account = deepseek(&f);
        assert!(f.hedy.account_needs_vpn(&account).unwrap());
        f.fs.add_git_root("/code/x");
        f.hedy
            .use_account(&f.dir("/code/x"), "deepseek", None)
            .unwrap();

        let err = f.hedy.start_task(new_task(&f, "/code/x")).unwrap_err();
        assert!(matches!(&err, AppError::VpnRequired { account } if account == "DeepSeek"));
        assert!(f.agents.requests().is_empty(), "nothing started");
        // Trying its key is a call too.
        assert!(matches!(
            f.hedy.check_api_key("deepseek"),
            Err(AppError::VpnRequired { .. })
        ));

        f.network.set_vpn(true);
        f.hedy.start_task(new_task(&f, "/code/x")).unwrap();
        assert!(matches!(
            &f.agents.last_request().backend,
            AgentBackend::OpenAiCompatible { require_vpn: Some(name), .. } if name == "DeepSeek"
        ));

        f.hedy.set_account_vpn("deepseek", false).unwrap();
        assert!(!f.hedy.account_needs_vpn(&account).unwrap());
    }

    #[test]
    fn one_account_asking_for_a_vpn_holds_the_whole_task() {
        let f = Fixture::new();
        f.add_claude("Personal");
        deepseek(&f);
        f.fs.add_git_root("/code/x");
        f.hedy
            .use_account(&f.dir("/code/x"), "personal", None)
            .unwrap();
        let assign = |account: &str| Assignment {
            account: AccountId::new(account).unwrap(),
            model: None,
        };
        f.hedy
            .set_project_phases(
                &f.dir("/code/x"),
                PhasePlan::from([
                    (Phase::Plan, assign("personal")),
                    (Phase::Implement, assign("deepseek")),
                ]),
            )
            .unwrap();
        // Claude plans first, and still waits: DeepSeek implements later.
        let err = f.hedy.start_task(new_task(&f, "/code/x")).unwrap_err();
        assert!(matches!(&err, AppError::VpnRequired { account } if account == "DeepSeek"));

        f.network.set_vpn(true);
        let task = f.hedy.start_task(new_task(&f, "/code/x")).unwrap();
        assert!(f.hedy.is_running(&task.id));

        // The VPN goes: the watch stops the task and says why.
        f.network.set_vpn(false);
        assert_eq!(f.hedy.enforce_vpn().unwrap(), vec![task.id.clone()]);
        assert!(!f.hedy.is_running(&task.id));
        let events = f.hedy.task_events(&task.id).unwrap();
        assert!(events.contains(&AgentEvent::VpnLost {
            account: "DeepSeek".into()
        }));
        // Nor does a new message reach an agent.
        let started = f.agents.requests().len();
        let _ = f.hedy.send_message(&task.id, "sigue");
        assert_eq!(f.agents.requests().len(), started);
        assert!(!f.hedy.is_running(&task.id));
    }

    #[test]
    fn tasks_without_such_accounts_are_left_alone() {
        let f = Fixture::new();
        f.add_claude("Personal");
        deepseek(&f);
        f.fs.add_git_root("/code/x");
        f.hedy
            .use_account(&f.dir("/code/x"), "personal", None)
            .unwrap();
        let task = f.hedy.start_task(new_task(&f, "/code/x")).unwrap();
        assert!(f.hedy.enforce_vpn().unwrap().is_empty());
        assert!(f.hedy.is_running(&task.id));
        f.hedy.remove_account("deepseek").unwrap();
        assert!(!f.hedy.any_account_needs_vpn().unwrap());
    }
}
