---
title: "hedy task"
description: "One task from the terminal: show it, its diff, accept, discard, stop or continue it"
sidebar:
  order: 3
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

One task from the terminal: show it, its diff, accept, discard, stop or continue it

```sh
hedy task [OPTIONS] <COMMAND>
```

**Subcommands**

- [`show`](#hedy-task-show): What a task did: state, account, files, its last words, tokens and what comes next
- [`diff`](#hedy-task-diff): A task's changes, colored and paged as git does
- [`accept`](#hedy-task-accept): Accept a task's changes: commit, merge into its base branch and remove its copy and branch
- [`discard`](#hedy-task-discard): Discard a task: remove its copy and branch
- [`revert`](#hedy-task-revert): Put files of a task back as they are on its base branch; the rest of its changes stay
- [`stop`](#hedy-task-stop): Stop a running task; it stays for review
- [`prune`](#hedy-task-prune): Remove copies and branches left by closed or gone tasks; never unmerged work
- [`say`](#hedy-task-say): Ask a task for something else and follow it here, like hedy do

## hedy task show

What a task did: state, account, files, its last words, tokens and what comes next

```sh
hedy task show [OPTIONS] [TASK]
```

**Arguments**

- `[TASK]`: The task: its short id (from hedy tasks), its id or last (by default: the project's latest).

## hedy task diff

A task's changes, colored and paged as git does

```sh
hedy task diff [OPTIONS] [TASK]
```

**Arguments**

- `[TASK]`: The task: its short id (from hedy tasks), its id or last (by default: the project's latest).

**Options**

- `--stat`: Only how much each file changed.
- `--no-pager`: Without a pager.

## hedy task accept

Accept a task's changes: commit, merge into its base branch and remove its copy and branch

```sh
hedy task accept [OPTIONS] [TASK]
```

**Arguments**

- `[TASK]`: The task: its short id (from hedy tasks), its id or last (by default: the project's latest).

**Options**

- `-m, --message <MESSAGE>`: Commit message (by default, the one Hedy proposes).
- `-y, --yes`: Without asking.

```text
Exit codes:
  0  accepted, or you cancelled it
  1  an error, or there were no changes to accept
  2  it needs something from you (a conflict, your folder on another branch, confirming without a terminal): it says what to do
```

## hedy task discard

Discard a task: remove its copy and branch

```sh
hedy task discard [OPTIONS] [TASK]
```

**Arguments**

- `[TASK]`: The task: its short id (from hedy tasks), its id or last (by default: the project's latest).

**Options**

- `-y, --yes`: Without asking.

## hedy task revert

Put files of a task back as they are on its base branch; the rest of its changes stay

```sh
hedy task revert [OPTIONS] <FILES>...
```

**Arguments**

- `<FILES>...`: The files, by their path in the project (as in hedy task diff --stat).

**Options**

- `-t, --task <TASK>`: The task: its short id (from hedy tasks), its id or last (by default: the project's latest).
- `-y, --yes`: Without asking.

## hedy task stop

Stop a running task; it stays for review

```sh
hedy task stop [OPTIONS] [TASK]
```

**Arguments**

- `[TASK]`: The task: its short id (from hedy tasks), its id or last (by default: the project's latest).

## hedy task prune

Remove copies and branches left by closed or gone tasks; never unmerged work

```sh
hedy task prune [OPTIONS]
```

**Options**

- `-y, --yes`: Without asking.

## hedy task say

Ask a task for something else and follow it here, like hedy do

```sh
hedy task say [OPTIONS] [TEXT]...
```

**Arguments**

- `[TEXT]...`: What else it has to do; before it, the task (by default, last).

**Options**

- `-y, --yes`: Answer yes to the plan, to each permission and to a flow's approvals; what Hedy denies by itself (blocked files, outside the copy, a protected project) stays denied.
- `--json`: Print NDJSON: one JSON line per event (started, the task's own by kind, ended); questions go to the terminal and notices to stderr.

```text
It asks in the terminal even when the output goes elsewhere (`| tee log`, `--json | jq`). Without a terminal nothing is answered for you: a plan waits in the app and a permission stops the task (with --yes, they are answered yes).

Exit codes:
  0    finished: ready for review, or no changes
  1    failed, or stopped on an error
  2    waits for your answer (plan, permission or approval), or there was no terminal to ask you
  130  you stopped it (Ctrl+C, Ctrl+D or closing the terminal)
```

