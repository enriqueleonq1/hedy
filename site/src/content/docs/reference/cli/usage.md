---
title: "hedy usage"
description: "Show how much of its plan each account has used, like /usage in each CLI"
sidebar:
  order: 23
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Show how much of its plan each account has used, like /usage in each CLI

```sh
hedy usage [OPTIONS]
```

**Options**

- `--cached`: Only what is cached, without asking anyone (instant).
- `--refresh`: Ask now, though never more than once every 3 min per account.
- `--short`: One short line for a prompt or a status bar (CP 83% · CT 34%); uses the cache unless --refresh.
- `--json`: JSON output.

