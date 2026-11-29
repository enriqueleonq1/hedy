---
title: "hedy review"
description: "Revisa un cambio contra las reglas escritas (tuyas, del proyecto y del equipo); solo avisa, nunca bloquea"
sidebar:
  order: 5
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Revisa un cambio contra las reglas escritas (tuyas, del proyecto y del equipo); solo avisa, nunca bloquea

```sh
hedy review [OPCIONES] [RANGO]
```

**Argumentos**

- `[RANGO]`: Un rango de commits (main..HEAD) o un commit; por defecto, lo que no tiene commit todavía.

**Opciones**

- `--staged`: Solo lo preparado para el commit (git add).
- `--task <TAREA>`: Los cambios de una tarea de Hedy (su id corto de hedy tasks, o last).
- `-a, --account <CUENTA>`: Cuenta que revisa (por defecto, la del proyecto; Hedy nunca elige otra).
- `-m, --model <MODELO>`: Modelo que revisa.
- `--json`: Avisos y reglas en JSON, para scripts y hooks.

