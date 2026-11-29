---
title: "hedy block"
description: "Files the AI does not read in the current project (with nothing: the list; empty by default, as in Claude Code)"
sidebar:
  order: 17
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Files the AI does not read in the current project (with nothing: the list; empty by default, as in Claude Code)

```sh
hedy block [OPTIONS] [PATTERNS]...
```

**Arguments**

- `[PATTERNS]...`: Names or patterns to add (.env, .env.*, *.pem).

**Options**

- `--remove`: Remove those patterns instead of adding them.
- `--usual`: Add the usual ones: .env, keys and credentials.
- `--clear`: Empty the list: the AI reads everything.

