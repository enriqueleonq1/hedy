---
title: Principles
description: The rules Hedy follows with your accounts, your code and your data, enforced in code.
---

Hedy works with your subscriptions, your API keys and your source code. These rules are enforced
in the code, not just promised here.

## 1. Hedy never touches your session tokens

Each subscription account lives in the CLI's own folder: `CLAUDE_CONFIG_DIR` for Claude Code,
`CODEX_HOME` for Codex, `GEMINI_CLI_HOME` for Gemini CLI and `KIMI_CODE_HOME` for Kimi Code. You
log in through the CLI's official flow, and the login stays in that folder.

Hedy never reads, copies or stores what's inside. It only chooses which folder the CLI uses when
it launches it. To know whether an account is logged in, it asks the CLI itself.

Antigravity has no folder setting, so Hedy allows one Antigravity account per computer.

## 2. Official binaries, unmodified

Hedy runs the `claude`, `codex`, `gemini`, `kimi` and `agy` you installed, through their official,
documented interfaces. It doesn't patch them, wrap them in a modified build or replace them. When
you want the plain CLI, `hedy run` opens it with the project's account.

Before launching a CLI, Hedy removes environment variables that would silently change the account
or the billing, such as `ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`, `OPENAI_API_KEY` or
`GEMINI_API_KEY`. That way a stray API key in your shell can't take over a subscription session.

## 3. It never switches accounts when you hit a limit

When an account reaches its plan limit, Hedy tells you and offers three choices:

- Wait until the limit resets.
- Hand the task to another provider.
- Use a paid API key.

It never moves your work to another subscription account on its own. You decide.

## 4. Protected projects are opt-in

By default, any account can work on any project. When you protect a project, it only ever uses
its assigned account, and that account isn't offered anywhere else:

```sh
hedy use work --protect
```

Nothing is protected or blocked until you ask for it.

## 5. API keys go to your system keyring

Keys for DeepSeek, GLM, Kimi and Gemini are stored in the operating system's keyring, never in a
file. `hedy doctor` only checks that a key is there; it never prints it.

## 6. You approve what the AI remembers

Agents can propose memory notes ("prices are stored in USD") and step-by-step skills, but a
proposal does nothing until you approve it. Agents only read approved notes.

```sh
hedy memory          # approved notes and pending proposals
hedy memory approve 12
```

Notes you write yourself with `hedy memory add` are approved at once. An AI session can't approve
anything.

## 7. Your repository stays clean

Files Hedy writes inside a repository, such as task copies under `.hedy/`, are listed in
`.git/info/exclude`. They never show up in `git status` and never end up in a commit.

## 8. Everything is local

There's no Hedy server, no telemetry and no account with us. Your data stays on your computer.
Personal sync and team memory go through a private git repository of yours (or your team's), and
everything in it is encrypted on each computer.

## See also

- [How Hedy works](/hedy/concepts/how-it-works/)
- [Accounts](/hedy/guides/accounts/)
- [Memory and skills](/hedy/guides/memory/)
