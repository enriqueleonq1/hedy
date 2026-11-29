---
title: "hedy use"
description: "Assign an account to the current project (registering it if new)"
sidebar:
  order: 9
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Assign an account to the current project (registering it if new)

```sh
hedy use [OPTIONS] <ACCOUNT>
```

**Arguments**

- `<ACCOUNT>`: Account id (see `hedy account list`).

**Options**

- `--protect`: Reserve the account for this project only.
- `--unprotect`: Remove the reservation.

