---
title: "hedy flow"
description: "Flows: a team of AIs working on one task, step by step"
sidebar:
  order: 13
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Flows: a team of AIs working on one task, step by step

```sh
hedy flow [OPTIONS] [COMMAND]
```

**Subcommands**

- [`list`](#hedy-flow-list): List Hedy's templates and the current project's and global flows (default)
- [`show`](#hedy-flow-show): Show a flow as text, by its name or its key
- [`run`](#hedy-flow-run): Start a flow with a request and follow it here: it asks you the approvals and permissions
- [`new`](#hedy-flow-new): Create a project flow by copying another one (a template by default); then `hedy flow edit`
- [`edit`](#hedy-flow-edit): Open a flow as text in your editor ($EDITOR) and save it if it is still valid
- [`import`](#hedy-flow-import): Save as yours a flow written as text (what `hedy flow show` prints); it starts by hand
- [`default`](#hedy-flow-default): The flow this project's «Change code» tasks start with (no name: shows it)
- [`share`](#hedy-flow-share): Share one of your flows with the project's team (admins only); it arrives on the next sync
- [`unshare`](#hedy-flow-unshare): Stop sharing one of the team's flows (admins only)
- [`allow`](#hedy-flow-allow): Allow on this PC the test command of one of the team's flows

## hedy flow list

List Hedy's templates and the current project's and global flows (default)

```sh
hedy flow list [OPTIONS]
```

## hedy flow show

Show a flow as text, by its name or its key

```sh
hedy flow show [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Flow name or key (essential, fix-loop…).

## hedy flow run

Start a flow with a request and follow it here: it asks you the approvals and permissions

```sh
hedy flow run [OPTIONS] <NAME> [REQUEST]
```

**Arguments**

- `<NAME>`: Flow name or key (essential, fix-loop…).
- `[REQUEST]`: What the team has to do (- or none: from stdin or your editor, as hedy do).

**Options**

- `-m, --model <MODEL>`: Model for the roles that have none of their own.
- `--permissions <MODE>`: What it does without asking, for this task only (as hedy permissions). Possible values: `manual`, `edits`, `auto`.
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

## hedy flow new

Create a project flow by copying another one (a template by default); then `hedy flow edit`

```sh
hedy flow new [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: The new flow's name.

**Options**

- `--from <SOURCE>`: The flow or template to copy (essential when not given).
- `--global`: For every project.

## hedy flow edit

Open a flow as text in your editor ($EDITOR) and save it if it is still valid

```sh
hedy flow edit [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Flow name or key.

## hedy flow import

Save as yours a flow written as text (what `hedy flow show` prints); it starts by hand

```sh
hedy flow import [OPTIONS] <FILE>
```

**Arguments**

- `<FILE>`: The file with the flow.

**Options**

- `--global`: For every project.
- `--replace`: Change your flow with the same name, if there is one.

## hedy flow default

The flow this project's «Change code» tasks start with (no name: shows it)

```sh
hedy flow default [OPTIONS] [NAME]
```

**Arguments**

- `[NAME]`: Flow name or key (essential, approval…).

**Options**

- `--clear`: Back to one AI, no flow.

## hedy flow share

Share one of your flows with the project's team (admins only); it arrives on the next sync

```sh
hedy flow share [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Flow name or key.

## hedy flow unshare

Stop sharing one of the team's flows (admins only)

```sh
hedy flow unshare [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: The team flow's name.

## hedy flow allow

Allow on this PC the test command of one of the team's flows

```sh
hedy flow allow [OPTIONS] <COMMAND>
```

**Arguments**

- `<COMMAND>`: The command, exactly.

