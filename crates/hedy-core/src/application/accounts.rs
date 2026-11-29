use std::path::Path;
use std::time::Duration;

use super::plan_usage::BALANCE_TIMEOUT;
use super::ports::{CapturedOutput, PlanUsageRecord, Secret};
use super::{AppError, AppResult, Hedy, Setting};
use crate::domain::plan_usage::{BalanceApi, KeyCheck};
use crate::domain::{
    Account, AccountId, Color, ConfigFolder, Credentials, DomainError, LaunchPurpose, LaunchSpec,
    LoginState, ModelFit, Project, Provider, model_fit,
};

/// Internal state, not a user setting: the address one API-key account calls
/// (the GLM Coding Plan, Kimi Code), over its provider's `api_url.*`.
fn api_url_key(id: &AccountId) -> String {
    format!("account.{id}.api_url")
}

/// Request to register an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub name: String,
    pub provider: Provider,
    /// API key account instead of a subscription login.
    pub api_key: bool,
    /// Adopt the CLI's existing default folder (e.g. `~/.claude`) instead of
    /// creating a Hedy-managed one.
    pub default_folder: bool,
    /// Defaults to the next palette color.
    pub color: Option<Color>,
}

impl Hedy {
    pub fn accounts(&self) -> AppResult<Vec<Account>> {
        Ok(self.store.list_accounts()?)
    }

    pub fn account(&self, id: &str) -> AppResult<Account> {
        self.accounts()?
            .into_iter()
            .find(|a| a.id.as_str() == id)
            .ok_or_else(|| AppError::AccountNotFound(id.to_owned()))
    }

    /// Registers the account and prepares its folder. Does not log in: call
    /// [`Hedy::login`] (subscription) or [`Hedy::set_api_key`] (API) next.
    pub fn add_account(&self, request: NewAccount) -> AppResult<Account> {
        let existing = self.accounts()?;
        let id = AccountId::from_name(&request.name)?;
        if existing.iter().any(|a| a.id == id) {
            return Err(AppError::AccountExists(id));
        }

        // A CLI that cannot be pointed at a folder only has its default one.
        let default_folder = request.default_folder || request.provider.folder_env_var().is_none();
        let credentials = if request.api_key {
            Credentials::ApiKey
        } else if default_folder {
            let taken = existing.iter().any(|a| {
                a.provider == request.provider
                    && a.credentials == Credentials::Subscription(ConfigFolder::Default)
            });
            if taken {
                return Err(AppError::DefaultFolderTaken(
                    request.provider.display_name(),
                ));
            }
            Credentials::Subscription(ConfigFolder::Default)
        } else {
            Credentials::Subscription(ConfigFolder::Managed(self.fs.account_folder(&id)))
        };
        let color = request
            .color
            .unwrap_or_else(|| Color::nth_in_palette(existing.len()));
        let account = Account::new(id, request.name, request.provider, credentials, color)?;

        if let Credentials::Subscription(ConfigFolder::Managed(folder)) = &account.credentials {
            self.fs.create_private_dir(folder)?;
            for (file, contents) in account.provider.folder_bootstrap() {
                self.fs.write_if_missing(&folder.join(file), contents)?;
            }
        }
        self.store.save_account(&account)?;
        Ok(account)
    }

    /// The CLI's official login flow, for a driving adapter that runs it in its
    /// own terminal (the app's PTY).
    pub fn login_spec(&self, id: &str) -> AppResult<LaunchSpec> {
        let account = self.account(id)?;
        if !account.is_subscription() {
            return Err(AppError::NotASubscription(account.id));
        }
        let program = self.binary_for(account.provider)?;
        Ok(
            LaunchSpec::for_account(&account, LaunchPurpose::Login, program.as_deref())?
                .expect("subscription providers always have a login command"),
        )
    }

    /// Runs the CLI's official login flow attached to the current terminal.
    pub fn login(&self, id: &str) -> AppResult<Option<i32>> {
        Ok(self.runner.run_interactive(&self.login_spec(id)?)?)
    }

    pub fn set_account_color(&self, id: &str, color: Color) -> AppResult<Account> {
        let mut account = self.account(id)?;
        account.color = color;
        self.store.save_account(&account)?;
        Ok(account)
    }

    /// Changes only the display name: the id (and with it the account folder
    /// and `hedy use <id>`) stays the same.
    pub fn rename_account(&self, id: &str, name: &str) -> AppResult<Account> {
        let mut account = self.account(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::EmptyAccountName.into());
        }
        account.name = name.to_owned();
        self.store.save_account(&account)?;
        Ok(account)
    }

    /// Asks the CLI (or the keyring) whether the account is ready to use.
    pub fn login_state(&self, account: &Account) -> AppResult<LoginState> {
        if !account.is_subscription() {
            // A keyring that cannot be read leaves this account unknown, not
            // the whole status screen broken.
            return Ok(match self.secrets.has_api_key(&account.id) {
                Ok(true) => LoginState::LoggedIn { plan: None },
                Ok(false) => LoginState::LoggedOut,
                Err(_) => LoginState::Unknown,
            });
        }
        let program = self.binary_for(account.provider)?;
        let Some(spec) =
            LaunchSpec::for_account(account, LaunchPurpose::LoginStatus, program.as_deref())?
        else {
            return Ok(LoginState::Unknown);
        };
        // A missing binary is not an error for status: the account is just unusable.
        let Ok(CapturedOutput { exit_code, stdout }) = self.runner.run_captured(&spec) else {
            return Ok(LoginState::Unknown);
        };
        Ok(LoginState::from_status_output(
            account.provider,
            exit_code,
            &stdout,
        ))
    }

    /// Registers an account defined in another Hedy data folder as it is (same
    /// id, folder and color). Evals use it to run on a separate database.
    pub fn adopt_account(&self, account: &Account) -> AppResult<()> {
        if self.accounts()?.iter().any(|a| a.id == account.id) {
            return Err(AppError::AccountExists(account.id.clone()));
        }
        Ok(self.store.save_account(account)?)
    }

    pub fn set_api_key(&self, id: &str, key: &str) -> AppResult<()> {
        let account = self.account(id)?;
        if account.is_subscription() {
            return Err(AppError::NotAnApiAccount(account.id));
        }
        let key = key.trim();
        if key.is_empty() {
            return Err(AppError::EmptyApiKey);
        }
        Ok(self.secrets.set_api_key(&account.id, key)?)
    }

    /// The address an API-key account calls: its own, else its provider's
    /// setting, else the official one.
    pub fn api_url_of(&self, account: &Account) -> AppResult<String> {
        if let Some(url) = self.own_api_url(account)? {
            return Ok(url);
        }
        match self.setting(Setting::ApiUrl(account.provider))? {
            Some(url) => Ok(url),
            None => Ok(account
                .provider
                .api_base_url()
                .ok_or(AppError::ProviderNotYetSupported(account.provider))?
                .to_owned()),
        }
    }

    /// The address set on this account alone, if any.
    pub fn own_api_url(&self, account: &Account) -> AppResult<Option<String>> {
        Ok(self.store.get_setting(&api_url_key(&account.id))?)
    }

    /// Sets (or with `None`, clears) the address of one API-key account.
    pub fn set_account_api_url(&self, id: &str, url: Option<&str>) -> AppResult<Account> {
        let account = self.account(id)?;
        if account.is_subscription() {
            return Err(AppError::NotAnApiAccount(account.id));
        }
        let url = url.map(str::trim).filter(|u| !u.is_empty());
        if let Some(url) = url
            && !(url.starts_with("https://") || url.starts_with("http://"))
        {
            return Err(AppError::InvalidApiUrl(url.to_owned()));
        }
        let url = url.map(|u| u.trim_end_matches('/'));
        self.store.set_setting(&api_url_key(&account.id), url)?;
        Ok(account)
    }

    /// Tries the saved key with a call that costs nothing: the balance where
    /// the provider has one, else the model list. Only 401/403 mean a bad key.
    pub fn check_api_key(&self, id: &str) -> AppResult<KeyCheck> {
        self.check_api_key_within(id, BALANCE_TIMEOUT)
    }

    /// [`Hedy::check_api_key`], waiting at most `timeout` (`hedy doctor`
    /// keeps short).
    pub(super) fn check_api_key_within(&self, id: &str, timeout: Duration) -> AppResult<KeyCheck> {
        let account = self.account(id)?;
        if account.is_subscription() {
            return Err(AppError::NotAnApiAccount(account.id));
        }
        // Trying the key is a call to the provider too: nothing, not even the
        // keyring, is touched for it without the VPN.
        self.ensure_vpn(&[&account])?;
        let key = self
            .secrets
            .api_key(&account.id)?
            .ok_or_else(|| AppError::MissingApiKey(account.id.clone()))?;
        let base_url = self.api_url_of(&account)?;
        let balance = BalanceApi::of(account.provider, &base_url);
        let url = KeyCheck::url(balance, &base_url);
        let (status, body) = match self.usage.api_get(&url, &Secret::new(key), timeout) {
            Ok(reply) => reply,
            Err(e) => {
                return Ok(KeyCheck::Unknown {
                    detail: e.to_string(),
                });
            }
        };
        let now = self.now_secs();
        // The balance it read is the account's reading too: the card shows it
        // now, not after the next refresh (at most every few minutes).
        if let Some(usage) = balance
            .filter(|_| (200..300).contains(&status))
            .and_then(|api| api.parse(&body, now))
        {
            self.store.set_plan_usage(
                &account.id,
                &PlanUsageRecord {
                    usage: Some(usage),
                    attempted_at: now,
                    problem: None,
                },
            )?;
        }
        Ok(KeyCheck::from_reply(balance, status, &body, now))
    }

    /// The account a task in `project` would use (`account`, else the
    /// project's) and how `model` fits it (`hedy do -m`).
    pub fn task_model_fit(
        &self,
        project: &Path,
        account: Option<&str>,
        model: &str,
    ) -> AppResult<(Account, ModelFit)> {
        let account = match account {
            Some(id) => self.account(id)?,
            None => {
                let project = self.project_at(project)?;
                let id = project.account.ok_or(AppError::NoAccountResolved)?;
                self.account(id.as_str())?
            }
        };
        let fit = model_fit(&account, model);
        Ok((account, fit))
    }

    /// Moves every project that uses `from` (as its account or on a step) to
    /// `to`, so `from` can be removed. A step keeps its model only when both
    /// accounts are of the same provider. Returns the projects moved.
    pub fn reassign_account(&self, from: &str, to: &str) -> AppResult<Vec<Project>> {
        let old = self.account(from)?;
        let new = self.account(to)?;
        if old.id == new.id {
            return Err(AppError::ReassignToItself(old.id));
        }
        let same_provider = old.provider == new.provider;
        let mut moved = Vec::new();
        for project in self.projects()? {
            let on_steps = project.phases.values().any(|a| a.account == old.id);
            if project.account.as_ref() == Some(&old.id) {
                // Steps on the project's account follow it there.
                self.use_account(&project.path, new.id.as_str(), None)?;
            } else if !on_steps {
                continue;
            }
            let project = self.project_at(&project.path)?;
            let mut phases = project.phases.clone();
            for assignment in phases.values_mut().filter(|a| a.account == old.id) {
                assignment.account = new.id.clone();
                if !same_provider {
                    assignment.model = None;
                }
            }
            let project = if phases == project.phases {
                project
            } else {
                self.set_project_phases(&project.path, phases)?
            };
            moved.push(project);
        }
        Ok(moved)
    }

    /// Unregisters the account. Its folder (and the login inside) is left untouched.
    pub fn remove_account(&self, id: &str) -> AppResult<Account> {
        let account = self.account(id)?;
        let projects: Vec<_> = self
            .projects()?
            .into_iter()
            .filter(|p| {
                p.account.as_ref() == Some(&account.id)
                    || p.phases.values().any(|a| a.account == account.id)
            })
            .map(|p| p.path)
            .collect();
        if !projects.is_empty() {
            return Err(AppError::AccountInUse {
                account: account.id,
                projects,
            });
        }
        if !account.is_subscription() {
            self.secrets.delete_api_key(&account.id)?;
            self.store.set_setting(&api_url_key(&account.id), None)?;
        }
        self.forget_account_vpn(&account.id)?;
        if self.default_account_id()?.as_ref() == Some(&account.id) {
            self.store
                .set_setting(&Setting::DefaultAccount.key(), None)?;
        }
        self.store.delete_account(&account.id)?;
        Ok(account)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::application::testing::Fixture;

    #[test]
    fn subscription_account_gets_a_managed_folder() {
        let f = Fixture::new();
        let account = f.add_claude("Claude personal");
        assert_eq!(account.id.as_str(), "claude-personal");
        let folder = PathBuf::from("/data/accounts/claude-personal");
        assert_eq!(
            account.credentials,
            Credentials::Subscription(ConfigFolder::Managed(folder.clone()))
        );
        assert!(f.fs.dirs().contains(&folder));
    }

    #[test]
    fn codex_folder_is_bootstrapped_for_file_credentials() {
        let f = Fixture::new();
        f.hedy
            .add_account(NewAccount {
                name: "ChatGPT".into(),
                provider: Provider::Codex,
                api_key: false,
                default_folder: false,
                color: None,
            })
            .unwrap();
        let files = f.fs.files();
        let (path, contents) = files.first().unwrap();
        assert_eq!(path, &PathBuf::from("/data/accounts/chatgpt/config.toml"));
        assert!(contents.contains("\"file\""));
    }

    #[test]
    fn default_folder_can_only_be_adopted_once_per_provider() {
        let f = Fixture::new();
        let request = |name: &str| NewAccount {
            name: name.into(),
            provider: Provider::Claude,
            api_key: false,
            default_folder: true,
            color: None,
        };
        let work = f.hedy.add_account(request("Trabajo")).unwrap();
        assert_eq!(
            work.credentials,
            Credentials::Subscription(ConfigFolder::Default)
        );
        assert!(f.fs.dirs().is_empty());
        assert!(matches!(
            f.hedy.add_account(request("Otra")),
            Err(AppError::DefaultFolderTaken(_))
        ));
    }

    #[test]
    fn duplicate_ids_are_rejected_and_colors_rotate() {
        let f = Fixture::new();
        let a = f.add_claude("Personal");
        let b = f.add_claude("Trabajo");
        assert_ne!(a.color, b.color);
        assert!(matches!(
            f.hedy.add_account(NewAccount {
                name: "personal".into(),
                provider: Provider::Codex,
                api_key: false,
                default_folder: false,
                color: None,
            }),
            Err(AppError::AccountExists(_))
        ));
    }

    #[test]
    fn login_runs_the_official_flow_in_the_account_folder() {
        let f = Fixture::new();
        f.add_claude("Personal");
        f.hedy.login("personal").unwrap();
        let spec = f.runner.interactive().pop().unwrap();
        assert_eq!(spec.program, "claude");
        assert_eq!(spec.args, vec!["auth", "login"]);
        assert_eq!(
            spec.env,
            vec![("CLAUDE_CONFIG_DIR".into(), "/data/accounts/personal".into())]
        );
    }

    #[test]
    fn account_color_can_change() {
        let f = Fixture::new();
        f.add_claude("Personal");
        let pink: Color = "rosa".parse().unwrap();
        f.hedy.set_account_color("personal", pink).unwrap();
        assert_eq!(f.hedy.account("personal").unwrap().color, pink);
    }

    #[test]
    fn renaming_keeps_the_id_and_folder() {
        let f = Fixture::new();
        let before = f.add_claude("Personal");
        let after = f.hedy.rename_account("personal", "  Claude casa ").unwrap();
        assert_eq!(after.name, "Claude casa");
        assert_eq!(
            (&after.id, &after.credentials),
            (&before.id, &before.credentials)
        );
        assert_eq!(f.hedy.account("personal").unwrap().name, "Claude casa");
        assert!(matches!(
            f.hedy.rename_account("personal", "   "),
            Err(AppError::Domain(DomainError::EmptyAccountName))
        ));
        assert!(matches!(
            f.hedy.rename_account("nadie", "X"),
            Err(AppError::AccountNotFound(_))
        ));
    }

    #[test]
    fn login_state_comes_from_the_cli() {
        let f = Fixture::new();
        let account = f.add_claude("Personal");
        f.runner
            .reply(r#"{"loggedIn":true,"subscriptionType":"max"}"#, 0);
        assert_eq!(
            f.hedy.login_state(&account).unwrap(),
            LoginState::LoggedIn {
                plan: Some("max".into())
            }
        );
    }

    #[test]
    fn api_keys_go_to_the_secret_store() {
        let f = Fixture::new();
        let kimi = f.add_kimi("Kimi");
        assert_eq!(f.hedy.login_state(&kimi).unwrap(), LoginState::LoggedOut);
        assert!(matches!(
            f.hedy.set_api_key("kimi", "  "),
            Err(AppError::EmptyApiKey)
        ));
        f.hedy.set_api_key("kimi", " sk-123 ").unwrap();
        assert_eq!(f.secrets.get("kimi").as_deref(), Some("sk-123"));
        assert!(matches!(
            f.hedy.login_state(&kimi).unwrap(),
            LoginState::LoggedIn { .. }
        ));
        assert!(matches!(
            f.hedy.login("kimi"),
            Err(AppError::NotASubscription(_))
        ));
    }

    #[test]
    fn removing_requires_no_assigned_projects() {
        let f = Fixture::new();
        f.add_claude("Personal");
        f.hedy
            .use_account(&f.dir("/code/hedy"), "personal", None)
            .unwrap();
        assert!(matches!(
            f.hedy.remove_account("personal"),
            Err(AppError::AccountInUse { .. })
        ));

        let kimi = f.add_kimi("Kimi");
        f.hedy.set_api_key("kimi", "sk").unwrap();
        f.hedy
            .set_setting(Setting::DefaultAccount, Some("kimi"))
            .unwrap();
        assert_eq!(f.hedy.remove_account("kimi").unwrap(), kimi);
        assert_eq!(f.secrets.get("kimi"), None);
        assert_eq!(f.hedy.setting(Setting::DefaultAccount).unwrap(), None);
    }

    #[test]
    fn reassigning_moves_the_projects_and_their_steps_then_removing_works() {
        use crate::domain::{Assignment, Phase};
        let f = Fixture::new();
        f.add_claude("Personal");
        f.add_claude("Trabajo");
        f.add_codex("Codex");
        f.hedy
            .use_account(&f.dir("/code/a"), "personal", None)
            .unwrap();
        f.hedy
            .use_account(&f.dir("/code/b"), "codex", None)
            .unwrap();
        let review = |account: &str| Assignment {
            account: AccountId::new(account).unwrap(),
            model: Some("opus".into()),
        };
        f.hedy
            .set_project_phases(
                &f.dir("/code/b"),
                [(Phase::Review, review("personal"))].into(),
            )
            .unwrap();
        f.hedy
            .use_account(&f.dir("/code/c"), "codex", None)
            .unwrap();

        assert!(matches!(
            f.hedy.reassign_account("personal", "personal"),
            Err(AppError::ReassignToItself(_))
        ));
        let moved = f.hedy.reassign_account("personal", "trabajo").unwrap();
        let paths: Vec<_> = moved.iter().map(|p| p.path.clone()).collect();
        assert_eq!(paths, [f.dir("/code/a"), f.dir("/code/b")]);
        let a = f.hedy.project_for(&f.dir("/code/a")).unwrap().unwrap();
        assert_eq!(a.account.unwrap().as_str(), "trabajo");
        let b = f.hedy.project_for(&f.dir("/code/b")).unwrap().unwrap();
        assert_eq!(
            b.account.unwrap().as_str(),
            "codex",
            "its own account stays"
        );
        assert_eq!(b.phases[&Phase::Review], review("trabajo"));
        f.hedy.remove_account("personal").unwrap();

        // To another provider, a step goes back to its default model.
        f.hedy.reassign_account("trabajo", "codex").unwrap();
        let b = f.hedy.project_for(&f.dir("/code/b")).unwrap().unwrap();
        assert_eq!(b.phases[&Phase::Review].model, None);
    }

    #[test]
    fn each_api_account_can_call_its_own_address() {
        let f = Fixture::new();
        let paygo = f.add("GLM trabajo", Provider::Glm, true);
        let plan = f.add("GLM plan", Provider::Glm, true);
        let url = |a: &Account| f.hedy.api_url_of(a).unwrap();
        assert_eq!(url(&paygo), "https://api.z.ai/api/paas/v4");

        f.hedy
            .set_account_api_url("glm-plan", Some(" https://api.z.ai/api/coding/paas/v4/ "))
            .unwrap();
        assert_eq!(url(&plan), "https://api.z.ai/api/coding/paas/v4");
        assert_eq!(
            url(&paygo),
            "https://api.z.ai/api/paas/v4",
            "only that account"
        );

        // The provider's setting is the default of the others.
        f.hedy
            .set_setting(
                Setting::ApiUrl(Provider::Glm),
                Some("https://open.bigmodel.cn/api/paas/v4"),
            )
            .unwrap();
        assert_eq!(url(&paygo), "https://open.bigmodel.cn/api/paas/v4");
        assert_eq!(url(&plan), "https://api.z.ai/api/coding/paas/v4");

        assert!(matches!(
            f.hedy.set_account_api_url("glm-plan", Some("api.z.ai")),
            Err(AppError::InvalidApiUrl(_))
        ));
        f.add_claude("Claude");
        assert!(matches!(
            f.hedy.set_account_api_url("claude", Some("https://x")),
            Err(AppError::NotAnApiAccount(_))
        ));
        f.hedy.set_account_api_url("glm-plan", Some("")).unwrap();
        assert_eq!(url(&plan), "https://open.bigmodel.cn/api/paas/v4");

        f.hedy
            .set_account_api_url("glm-plan", Some("https://api.z.ai/api/coding/paas/v4"))
            .unwrap();
        f.hedy.remove_account("glm-plan").unwrap();
        assert_eq!(f.hedy.own_api_url(&plan).unwrap(), None, "removed with it");
    }

    #[test]
    fn a_model_is_checked_against_the_account_the_task_would_use() {
        let f = Fixture::new();
        f.add_claude("Personal");
        f.add("GLM", Provider::Glm, true);
        f.hedy
            .use_account(&f.dir("/code/x"), "personal", None)
            .unwrap();
        let fit = |account, model| {
            f.hedy
                .task_model_fit(&f.dir("/code/x"), account, model)
                .unwrap()
        };
        assert_eq!(fit(None, "sonnet").1, ModelFit::Known);
        let (account, wrong) = fit(None, "glm-5.3");
        assert_eq!(account.id.as_str(), "personal");
        assert!(matches!(wrong, ModelFit::Wrong { .. }));
        assert_eq!(fit(Some("glm"), "glm-5.3").1, ModelFit::Known);
        assert!(matches!(
            fit(Some("glm"), "glm-9"),
            (_, ModelFit::Unknown { .. })
        ));
    }

    #[test]
    fn a_key_is_tried_with_a_call_that_costs_nothing() {
        let f = Fixture::new();
        f.add("GLM", Provider::Glm, true);
        assert!(matches!(
            f.hedy.check_api_key("glm"),
            Err(AppError::MissingApiKey(_))
        ));
        f.hedy.set_api_key("glm", "sk-g").unwrap();
        f.probe.reply_api(401, r#"{"error":"bad key"}"#);
        assert_eq!(
            f.hedy.check_api_key("glm").unwrap(),
            KeyCheck::Rejected { status: 401 }
        );
        f.probe.reply_api(200, r#"{"data":[]}"#);
        assert_eq!(
            f.hedy.check_api_key("glm").unwrap(),
            KeyCheck::Works { balance: None }
        );

        f.add("DeepSeek", Provider::DeepSeek, true);
        f.hedy.set_api_key("deepseek", "sk-d").unwrap();
        f.probe.reply_api(
            200,
            r#"{"is_available":true,"balance_infos":[{"currency":"USD","total_balance":"2.00"}]}"#,
        );
        let KeyCheck::Works { balance: Some(b) } = f.hedy.check_api_key("deepseek").unwrap() else {
            panic!("expected a balance");
        };
        assert_eq!(b.available, 2.0);
        // It is the account's reading at once.
        let shown = f.hedy.plan_usage("deepseek").unwrap();
        assert_eq!(shown.usage.unwrap().balance.unwrap().available, 2.0);
        assert_eq!(
            f.probe.balance_calls(),
            [
                (
                    "https://api.z.ai/api/paas/v4/models".to_owned(),
                    "sk-g".to_owned()
                ),
                (
                    "https://api.z.ai/api/paas/v4/models".to_owned(),
                    "sk-g".to_owned()
                ),
                (
                    "https://api.deepseek.com/user/balance".to_owned(),
                    "sk-d".to_owned()
                ),
            ]
        );
    }
}
