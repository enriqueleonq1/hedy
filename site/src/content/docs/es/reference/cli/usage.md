---
title: "hedy usage"
description: "Cuánto del plan lleva usado cada cuenta, como /usage en cada CLI"
sidebar:
  order: 23
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Cuánto del plan lleva usado cada cuenta, como /usage en cada CLI

```sh
hedy usage [OPCIONES]
```

**Opciones**

- `--cached`: Solo lo guardado, sin preguntar a nadie (al instante).
- `--refresh`: Pregunta ahora, aunque nunca más de una vez cada 3 min por cuenta.
- `--short`: Una línea corta para el prompt o la barra de estado (CP 83% · CT 34%); usa lo guardado salvo con --refresh.
- `--json`: Salida en JSON.

