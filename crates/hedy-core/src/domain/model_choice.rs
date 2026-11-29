//! Whether a model name fits the account it goes to (`hedy do -m`). Only
//! what is clearly wrong stops: an API can take models newer than Hedy's
//! list, so an unknown one there is only worth a word.

use super::{Account, Provider};

/// Claude Code's aliases (code.claude.com/docs/en/model-config); a full id
/// (`claude-…`) works too, and both take `[1m]` for the long context.
const CLAUDE_ALIASES: &[&str] = &["fable", "opus", "sonnet", "haiku", "default", "opusplan"];

/// The aliases offered first, as the app suggests them.
const CLAUDE_SUGGESTED: &[&str] = &["fable", "opus", "sonnet", "haiku"];

/// How a model name fits an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelFit {
    /// One the account is known to take.
    Known,
    /// Not one Hedy knows, though it may work (an API's newer model): it is
    /// used, with these suggestions.
    Unknown { suggestions: Vec<&'static str> },
    /// Clearly not for this account (a misspelled alias, another provider's
    /// model): nothing should start with it.
    Wrong { suggestions: Vec<&'static str> },
    /// The account's CLI picks its own model and takes none from Hedy.
    Ignored,
}

impl Provider {
    /// Models suggested for this provider, as the app lists them; any other
    /// name the provider takes can be used.
    pub fn suggested_models(self) -> &'static [&'static str] {
        match self {
            Self::Claude => CLAUDE_SUGGESTED,
            Self::Kimi => &["kimi-k3.1-pro", "kimi-k3.1-pro-highspeed", "kimi-k3"],
            Self::Gemini => &["gemini-4-hydrogen", "gemini-4-carbon", "gemini-3.8-flash"],
            Self::DeepSeek => &["deepseek-v4-pro", "deepseek-flash"],
            Self::Glm => &["glm-5.3", "glm-5.3-flash"],
            Self::Codex | Self::Antigravity => &[],
        }
    }
}

/// A Claude model name: an alias or a full id, with `[1m]` or not.
fn is_claude_model(model: &str) -> bool {
    let model = model.to_lowercase();
    let model = model.strip_suffix("[1m]").unwrap_or(&model);
    CLAUDE_ALIASES.contains(&model) || model.starts_with("claude-")
}

/// A model of another provider than `provider` (by its name's prefix).
fn belongs_elsewhere(provider: Provider, model: &str) -> bool {
    let model = model.to_lowercase();
    let prefixes: &[(Provider, &str)] = &[
        (Provider::Gemini, "gemini-"),
        (Provider::Glm, "glm-"),
        (Provider::DeepSeek, "deepseek-"),
        (Provider::Kimi, "kimi-"),
    ];
    (provider != Provider::Claude && is_claude_model(&model))
        || prefixes
            .iter()
            .any(|(p, prefix)| *p != provider && model.starts_with(prefix))
}

/// How `model` fits `account`.
pub fn model_fit(account: &Account, model: &str) -> ModelFit {
    let provider = account.provider;
    let suggested = provider.suggested_models();
    let known = suggested.iter().any(|m| m.eq_ignore_ascii_case(model));
    if !account.is_subscription() {
        return match known {
            true => ModelFit::Known,
            false => ModelFit::Unknown {
                suggestions: suggested.to_vec(),
            },
        };
    }
    match provider {
        Provider::Claude if is_claude_model(model) => ModelFit::Known,
        Provider::Claude => ModelFit::Wrong {
            suggestions: suggested.to_vec(),
        },
        // Codex's list changes often: only another provider's model is wrong.
        Provider::Codex if belongs_elsewhere(provider, model) => ModelFit::Wrong {
            suggestions: Vec::new(),
        },
        Provider::Codex => ModelFit::Known,
        _ if provider.model_flag().is_none() => ModelFit::Ignored,
        _ if known
            || model
                .to_lowercase()
                .starts_with(&format!("{}-", provider.as_str())) =>
        {
            ModelFit::Known
        }
        _ => ModelFit::Unknown {
            suggestions: suggested.to_vec(),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::{AccountId, Color, ConfigFolder, Credentials};

    fn account(provider: Provider, api: bool) -> Account {
        Account {
            id: AccountId::new("x").unwrap(),
            name: "X".into(),
            provider,
            credentials: if api {
                Credentials::ApiKey
            } else {
                Credentials::Subscription(ConfigFolder::Managed(PathBuf::from("/x")))
            },
            color: Color::rgb(0, 0, 0),
        }
    }

    #[test]
    fn claude_takes_its_aliases_and_full_ids_and_nothing_else() {
        let claude = account(Provider::Claude, false);
        for model in [
            "opus",
            "Sonnet",
            "haiku",
            "fable",
            "opus[1m]",
            "claude-haiku-5-5",
        ] {
            assert_eq!(model_fit(&claude, model), ModelFit::Known, "{model}");
        }
        for model in ["sonet", "gpt-5", "glm-5.3"] {
            assert_eq!(
                model_fit(&claude, model),
                ModelFit::Wrong {
                    suggestions: vec!["fable", "opus", "sonnet", "haiku"]
                },
                "{model}"
            );
        }
    }

    #[test]
    fn codex_refuses_only_another_providers_model() {
        let codex = account(Provider::Codex, false);
        assert_eq!(model_fit(&codex, "gpt-7-codex"), ModelFit::Known);
        assert_eq!(model_fit(&codex, "anything-new"), ModelFit::Known);
        for model in ["opus", "claude-sonnet-5", "gemini-4-carbon"] {
            assert!(
                matches!(model_fit(&codex, model), ModelFit::Wrong { .. }),
                "{model}"
            );
        }
    }

    #[test]
    fn an_api_key_takes_any_model_with_a_word_when_unknown() {
        let glm = account(Provider::Glm, true);
        assert_eq!(model_fit(&glm, "glm-5.3"), ModelFit::Known);
        assert_eq!(
            model_fit(&glm, "glm-6"),
            ModelFit::Unknown {
                suggestions: vec!["glm-5.3", "glm-5.3-flash"]
            }
        );
        assert!(matches!(
            model_fit(&account(Provider::Gemini, true), "opus"),
            ModelFit::Unknown { .. }
        ));
    }

    #[test]
    fn acp_clis_without_a_model_flag_ignore_it() {
        assert_eq!(
            model_fit(&account(Provider::Kimi, false), "kimi-k3"),
            ModelFit::Ignored
        );
        let gemini = account(Provider::Gemini, false);
        assert_eq!(model_fit(&gemini, "gemini-5-pro"), ModelFit::Known);
        assert!(matches!(
            model_fit(&gemini, "opus"),
            ModelFit::Unknown { .. }
        ));
    }
}
