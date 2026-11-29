---
title: "hedy do"
description: "Ask one AI for something with the project's way of working and follow it here: correct the plan or approve it with Enter"
sidebar:
  order: 1
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Ask one AI for something with the project's way of working and follow it here: correct the plan or approve it with Enter

```sh
hedy do [OPTIONS] [REQUEST]...
```

**Arguments**

- `[REQUEST]...`: What it has to do (- or none with a pipe: from stdin; none in a terminal: in your editor); with -c, the task to continue before it (by default, last).

**Options**

- `-c, --continue`: Continue a task with this request, in its same session and copy.
- `--plan`: This time, propose a plan and wait for your OK.
- `--direct`: This time, start right away, without a plan.
- `-m, --model <MODEL>`: Model for this task.
- `-a, --account <ACCOUNT>`: Account for this task, in all its phases (a protected project only uses its own).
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

