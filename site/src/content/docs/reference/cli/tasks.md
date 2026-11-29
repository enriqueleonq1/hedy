---
title: "hedy tasks"
description: "Show running and recent tasks with their short id, those that need you first. Inside a project, only its own"
sidebar:
  order: 2
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Show running and recent tasks with their short id, those that need you first. Inside a project, only its own

```sh
hedy tasks [OPTIONS]
```

**Options**

- `--json`: As JSON, for scripts (stable fields).
- `--project <PROJECT>`: Only those of this project (its name or its folder).
- `--all`: Those of every project, even inside one.

