---
title: Introduction
description: What Hedy is, who it is for, and what it does and doesn't do.
---

Hedy is a desktop app and a `hedy` command for working with several coding AIs, and several
accounts for each one, from one place.

![Hedy's home screen: what needs you across projects, and the plan usage of every account](../../../assets/home.png)

## Who it is for

You'll get the most out of Hedy if you:

- Have more than one subscription (a work Claude account and a personal one, a ChatGPT plan, a
  Kimi Code plan…) and want each project to always use the right one.
- Use more than one AI and want to hand a task to another when one hits its limit.
- Want to review every change before it touches your folder.

## What it does

- **Accounts and providers.** Claude Code, Codex, Gemini CLI, Kimi Code and Antigravity with your
  subscriptions, plus DeepSeek, GLM, Kimi and Gemini by API key. Each project knows which account
  it uses.
- **Tasks in their own copy.** Every task works in a separate git worktree, so several can run at
  once and your folder stays untouched until you accept.
- **Review, then accept.** See the diff, comment on lines, check the change against your written
  rules, and merge it with a commit message already written.
- **Plan usage and limits.** The same numbers `/usage` gives you, for every account. When a limit
  hits, Hedy offers to wait, hand the task to another AI, or use an API key.
- **Memory and skills you approve.** Agents propose notes and step-by-step skills; nothing is used
  until you approve it.
- **Flows.** Several AIs on one task: one plans, another implements, the tests gate it, another
  reviews, and you approve.
- **The terminal.** `hedy do "<request>"` runs a task and follows it live. Everything you do in the
  app you can also script from the command line.

## What it doesn't do

- **It doesn't replace the CLIs.** Hedy runs the official `claude`, `codex`, `gemini`, `kimi` and
  `agy` binaries, unmodified. You install them and log in through their own flow.
- **It never sees your session tokens.** Each subscription account lives in the CLI's own folder;
  Hedy only picks which folder to use when it launches the CLI.
- **It never switches accounts on its own.** On a limit, it asks you.
- **It has no server.** Everything runs on your computer, with no telemetry and no account with us.

For now, Hedy runs on Arch-based Linux distributions. Other distros, macOS and Windows are a work
in progress; see [Installation](/hedy/start/installation/).

## Next steps

- [Quick start](/hedy/start/quick-start/): from zero to your first accepted task.
- [Installation](/hedy/start/installation/): packages, requirements and updates.
- [Principles](/hedy/concepts/principles/): the rules Hedy enforces in code.
