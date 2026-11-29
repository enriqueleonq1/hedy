---
title: "hedy permissions"
description: "What the current project's new tasks do without asking (with nothing: the current mode)"
sidebar:
  order: 16
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

What the current project's new tasks do without asking (with nothing: the current mode)

```sh
hedy permissions [OPTIONS] [MODE]
```

**Arguments**

- `[MODE]`: manual: everything asks · edits: edits go through · auto: commands too, except risky ones. Possible values: `manual`, `edits`, `auto`.

