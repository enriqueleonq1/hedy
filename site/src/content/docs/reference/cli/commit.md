---
title: "hedy commit"
description: "Suggest a commit message for what you staged (git add) and commit it with your git"
sidebar:
  order: 6
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Suggest a commit message for what you staged (git add) and commit it with your git

```sh
hedy commit [OPTIONS]
```

**Options**

- `-a, --account <ACCOUNT>`: Account that writes the message (by default, the project's or the default one).
- `-m, --model <MODEL>`: Model to use (by default, the account's).
- `--print`: Only print the message: git commit -m "$(hedy commit --print)".
- `-y, --yes`: Commit without asking.

