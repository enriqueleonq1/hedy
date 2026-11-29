---
title: "Command reference"
description: "Every hedy command and its options, exactly as its help shows them."
sidebar:
  label: "Overview"
  order: 0
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Each page comes from `hedy`'s own help: it is what you see with `hedy <command> --help`, in your language.

```sh
hedy [OPTIONS] [COMMAND]
```

## Day to day

- [`hedy do`](/hedy/reference/cli/do/): Ask one AI for something with the project's way of working and follow it here: correct the plan or approve it with Enter
- [`hedy tasks`](/hedy/reference/cli/tasks/): Show running and recent tasks with their short id, those that need you first. Inside a project, only its own
- [`hedy task`](/hedy/reference/cli/task/): One task from the terminal: show it, its diff, accept, discard, stop or continue it
- [`hedy ask`](/hedy/reference/cli/ask/): Ask a quick question from the terminal; it also shows in Hedy → Conversations
- [`hedy review`](/hedy/reference/cli/review/): Check a change against the written rules (yours, the project's and the team's); it only warns, never blocks
- [`hedy commit`](/hedy/reference/cli/commit/): Suggest a commit message for what you staged (git add) and commit it with your git
- [`hedy run`](/hedy/reference/cli/run/): Open the official CLI with the project's account
- [`hedy status`](/hedy/reference/cli/status/): Show the accounts, their login and the current project
- [`hedy use`](/hedy/reference/cli/use/): Assign an account to the current project (registering it if new)

## Project and memory

- [`hedy new`](/hedy/reference/cli/new/): Start a project from scratch: create its folder with git and register it
- [`hedy memory`](/hedy/reference/cli/memory/): Project memory: approved notes and proposals from your AIs
- [`hedy skills`](/hedy/reference/cli/skills/): Learned skills: procedures your AIs propose and you approve
- [`hedy flow`](/hedy/reference/cli/flow/): Flows: a team of AIs working on one task, step by step
- [`hedy roles`](/hedy/reference/cli/roles/): The flows' role library: Hedy's and yours
- [`hedy template`](/hedy/reference/cli/template/): Prompt templates for Hedy's chat, global or for the project
- [`hedy permissions`](/hedy/reference/cli/permissions/): What the current project's new tasks do without asking (with nothing: the current mode)
- [`hedy block`](/hedy/reference/cli/block/): Files the AI does not read in the current project (with nothing: the list; empty by default, as in Claude Code)
- [`hedy client`](/hedy/reference/cli/client/): Set who the current project is for, to group usage by client

## Accounts and team

- [`hedy account`](/hedy/reference/cli/account/): Manage accounts
- [`hedy team`](/hedy/reference/cli/team/): A team's shared memory, in its own git repo (by default, the status)
- [`hedy sync`](/hedy/reference/cli/sync/): Your memory, skills, templates and themes, the same on every PC (by default, the status)

## Diagnostics and settings

- [`hedy doctor`](/hedy/reference/cli/doctor/): Check the CLIs, the accounts and Hedy, and warn when a CLI changed version
- [`hedy usage`](/hedy/reference/cli/usage/): Show how much of its plan each account has used, like /usage in each CLI
- [`hedy summary`](/hedy/reference/cli/summary/): Show usage (tokens) by client and by project; estimated cost for API keys only
- [`hedy commands`](/hedy/reference/cli/commands/): The slash commands and skills an account has, as its CLI reports them
- [`hedy config`](/hedy/reference/cli/config/): Settings (the keys are in `hedy config --help`)
- [`hedy completions`](/hedy/reference/cli/completions/): Generate completions for your shell (bash, zsh or fish)

## Global options

They work with every command.

- `-C, --dir <FOLDER>`: Folder the project is resolved from (by default, the current one).
- `-h, --help`: Print help.
- `-V, --version`: Print version.

```text
Without a subcommand, shows the status of the current project and what you can do next.
```

