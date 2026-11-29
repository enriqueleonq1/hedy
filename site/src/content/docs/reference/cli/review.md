---
title: "hedy review"
description: "Check a change against the written rules (yours, the project's and the team's); it only warns, never blocks"
sidebar:
  order: 5
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Check a change against the written rules (yours, the project's and the team's); it only warns, never blocks

```sh
hedy review [OPTIONS] [COMMITS]
```

**Arguments**

- `[COMMITS]`: A range of commits (main..HEAD) or one commit; by default, what is not committed yet.

**Options**

- `--staged`: Only what is staged for the commit (git add).
- `--task <TASK>`: A Hedy task's changes (its short id from hedy tasks, or last).
- `-a, --account <ACCOUNT>`: Account that checks (by default, the project's; Hedy never picks another).
- `-m, --model <MODEL>`: Model that checks.
- `--json`: Warnings and rules as JSON, for scripts and hooks.

