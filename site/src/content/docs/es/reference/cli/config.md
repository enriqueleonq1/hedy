---
title: "hedy config"
description: "Ajustes (las claves están en `hedy config --help`)"
sidebar:
  order: 26
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Ajustes (las claves están en `hedy config --help`)

```sh
hedy config [OPCIONES] <COMANDO>
```

```text
Claves:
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

**Subcomandos**

- [`get`](#hedy-config-get): Muestra el valor de un ajuste
- [`set`](#hedy-config-set): Cambia un ajuste
- [`unset`](#hedy-config-unset): Borra un ajuste

## hedy config get

Muestra el valor de un ajuste

```sh
hedy config get [OPCIONES] <CLAVE>
```

**Argumentos**

- `<CLAVE>`: La clave del ajuste (lista abajo).

```text
Claves:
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

Cambia un ajuste

```sh
hedy config set [OPCIONES] <CLAVE> <VALOR>
```

**Argumentos**

- `<CLAVE>`: La clave del ajuste (lista abajo).
- `<VALOR>`: Su valor nuevo.

```text
Claves:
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

Borra un ajuste

```sh
hedy config unset [OPCIONES] <CLAVE>
```

**Argumentos**

- `<CLAVE>`: La clave del ajuste (lista abajo).

```text
Claves:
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

