---
title: "hedy new"
description: "Start a project from scratch: create its folder with git and register it"
sidebar:
  order: 10
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Start a project from scratch: create its folder with git and register it

```sh
hedy new [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Project name; the folder gets a safe version ("My shop" → my-shop).

**Options**

- `--in <FOLDER>`: Where to create it (by default, where your other projects are, or ~/Projects).
- `-a, --account <ACCOUNT>`: The project's account (by default, the default one).
- `--protect`: Reserve the account for this project only.

