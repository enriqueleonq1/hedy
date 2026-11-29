---
title: "hedy config"
description: "Settings (the keys are in `hedy config --help`)"
sidebar:
  order: 26
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Settings (the keys are in `hedy config --help`)

```sh
hedy config [OPTIONS] <COMMAND>
```

```text
Keys:
  default_account
  binary.claude
  binary.codex
  binary.gemini
  binary.kimi
  binary.antigravity
  api_url.gemini
  api_price.gemini
  api_url.kimi
  api_price.kimi
  api_url.deepseek
  api_price.deepseek
  api_url.glm
  api_price.glm
  ui.theme
  ui.theme.dark
  ui.theme.light
  ui.name
  ui.language
  ui.onboarded
  ui.notifications
  code_map.binary
  context_saving
```

**Subcommands**

- [`get`](#hedy-config-get): Show a setting's value
- [`set`](#hedy-config-set): Change a setting
- [`unset`](#hedy-config-unset): Clear a setting

## hedy config get

Show a setting's value

```sh
hedy config get [OPTIONS] <KEY>
```

**Arguments**

- `<KEY>`: The setting's key (listed below).

```text
Keys:
  default_account
  binary.claude
  binary.codex
  binary.gemini
  binary.kimi
  binary.antigravity
  api_url.gemini
  api_price.gemini
  api_url.kimi
  api_price.kimi
  api_url.deepseek
  api_price.deepseek
  api_url.glm
  api_price.glm
  ui.theme
  ui.theme.dark
  ui.theme.light
  ui.name
  ui.language
  ui.onboarded
  ui.notifications
  code_map.binary
  context_saving
```

## hedy config set

Change a setting

```sh
hedy config set [OPTIONS] <KEY> <VALUE>
```

**Arguments**

- `<KEY>`: The setting's key (listed below).
- `<VALUE>`: Its new value.

```text
Keys:
  default_account
  binary.claude
  binary.codex
  binary.gemini
  binary.kimi
  binary.antigravity
  api_url.gemini
  api_price.gemini
  api_url.kimi
  api_price.kimi
  api_url.deepseek
  api_price.deepseek
  api_url.glm
  api_price.glm
  ui.theme
  ui.theme.dark
  ui.theme.light
  ui.name
  ui.language
  ui.onboarded
  ui.notifications
  code_map.binary
  context_saving
```

## hedy config unset

Clear a setting

```sh
hedy config unset [OPTIONS] <KEY>
```

**Arguments**

- `<KEY>`: The setting's key (listed below).

```text
Keys:
  default_account
  binary.claude
  binary.codex
  binary.gemini
  binary.kimi
  binary.antigravity
  api_url.gemini
  api_price.gemini
  api_url.kimi
  api_price.kimi
  api_url.deepseek
  api_price.deepseek
  api_url.glm
  api_price.glm
  ui.theme
  ui.theme.dark
  ui.theme.light
  ui.name
  ui.language
  ui.onboarded
  ui.notifications
  code_map.binary
  context_saving
```

