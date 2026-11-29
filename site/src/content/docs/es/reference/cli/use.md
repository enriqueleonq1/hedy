---
title: "hedy use"
description: "Asigna una cuenta al proyecto actual (lo registra si es nuevo)"
sidebar:
  order: 9
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Asigna una cuenta al proyecto actual (lo registra si es nuevo)

```sh
hedy use [OPCIONES] <CUENTA>
```

**Argumentos**

- `<CUENTA>`: Identificador de la cuenta (mira `hedy account list`).

**Opciones**

- `--protect`: Reserva la cuenta solo para este proyecto.
- `--unprotect`: Quita la reserva.

