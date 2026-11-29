---
title: How Hedy works
description: Tasks in git worktrees, account folders chosen at launch, how each AI is driven, and where your data lives.
---

Hedy sits between you and the official AI CLIs. It doesn't do the AI work itself: it starts the
right CLI with the right account, in a safe copy of your project, and gives you one place to
follow, review and accept what it did.

```text
   Hedy app          hedy command
        \               /
         \             /
       Hedy (same data: ~/.local/share/hedy)
                  |
                  |  picks the account folder, strips billing variables
                  v
   claude · codex · gemini · kimi · agy      or      API-key agent
                  |                                  (DeepSeek, GLM, Kimi, Gemini)
                  v
     the task's copy: <project>/.hedy/worktrees/<task>
                  |
                  |  you review and accept
                  v
         commit + merge into your branch
```

## Projects and accounts

A project is a git repository Hedy knows about. Each project has an account; if it has none, it
uses your default account. You set it with `hedy use <account>` in the folder, or from the
project's settings in the app.

When Hedy launches a subscription CLI, it sets that account's folder (`CLAUDE_CONFIG_DIR`,
`CODEX_HOME`, `GEMINI_CLI_HOME` or `KIMI_CODE_HOME`) and nothing else about the login. Accounts
you add with Hedy get their own folder; `--default-folder` reuses the one the CLI already uses,
such as `~/.claude`. Hedy also removes variables like `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`, so
the CLI always uses the folder's login.

## Tasks run in git worktrees

Every task that changes code gets its own [git worktree](https://git-scm.com/docs/git-worktree):
a separate checkout under `.hedy/worktrees/`, on its own `hedy/…` branch, forked from your current
commit. That means:

- **Your folder doesn't change** while the AI works. You can keep editing, or run several tasks
  at once.
- **Builds and tests still work.** Ignored dependency folders such as `node_modules` or `.venv`
  are linked from your main folder, so nothing needs reinstalling.
- **Accepting is plain git.** Hedy commits in the task's copy and merges into your base branch,
  with your git, your hooks and your credentials. If your folder is on another branch or has
  uncommitted changes, the commit stays on the task's branch and Hedy tells you why.
- **Discarding** removes the copy and its branch.

Quick questions that don't change code run without a branch.

## How each AI is driven

Hedy talks to each CLI through its official, documented interface:

| AI | How Hedy runs it |
| --- | --- |
| Claude Code | `claude -p` with streamed JSON |
| Codex | `codex app-server` |
| Gemini CLI, Kimi Code, Antigravity | ACP (Agent Client Protocol) |
| DeepSeek, GLM, Kimi, Gemini by API key | Hedy's own agent |

Whatever the AI, its requests to edit files or run commands become the same permission cards in
the app and the same prompts in the terminal. Each project's permission mode (Manual, Accept
edits or Automatic) decides what runs without asking; risky commands and anything outside the
task's copy still ask. Files you've told Hedy to keep from the AI stay unread.

### API-key agents

DeepSeek, GLM, Kimi and Gemini keys don't need a CLI. Hedy runs a small agent of its own that
gives the model a few tools (list, read, search, write, edit and run) and executes them itself.
Reads stay inside the task's copy, and writes and commands go through the same permission cards
as the CLIs.

### Checks after each turn

If the project's way of working includes them, Hedy runs the project's tests in the task's copy
after the AI's turn, sandboxed with bubblewrap and without network. A failure goes back to the AI
once, then the task is ready for you with what failed.

## Memory

Hedy gives each task your approved notes and skills, and lets the agent propose new ones. For the
CLIs this goes through a small local memory server (an MCP server) that Hedy starts with the task;
API-key agents get the same tools directly. Proposals wait for your approval before any agent
reads them.

## Where your data lives

| What | Where |
| --- | --- |
| Projects, tasks, memory, settings | `~/.local/share/hedy/hedy.db` |
| Folders of the accounts Hedy created | `~/.local/share/hedy/accounts/<account>` |
| API keys | your system keyring |
| Task copies | `<project>/.hedy/worktrees/`, excluded from git |

Set `HEDY_DATA_DIR` to use another data folder. It's handy to try Hedy without touching your real
setup:

```sh
HEDY_DATA_DIR=/tmp/hedy-test hedy status
```

## The app and the command share everything

The desktop app and the `hedy` command read and write the same data. A task you start with
`hedy do` shows up in the app, a plan can wait in the app for your approval, and an account you
add in one is there in the other. Use whichever fits the moment.

## See also

- [Principles](/hedy/concepts/principles/)
- [Tasks and review](/hedy/guides/tasks/)
- [The terminal](/hedy/guides/terminal/)
