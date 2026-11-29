---
title: "hedy block"
description: "Archivos que la IA no lee en el proyecto actual (sin nada: la lista; vacía por defecto, como en Claude Code)"
sidebar:
  order: 17
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Archivos que la IA no lee en el proyecto actual (sin nada: la lista; vacía por defecto, como en Claude Code)

```sh
hedy block [OPCIONES] [PATRONES]...
```

**Argumentos**

- `[PATRONES]...`: Nombres o patrones a agregar (.env, .env.*, *.pem).

**Opciones**

- `--remove`: Quita esos patrones en vez de agregarlos.
- `--usual`: Agrega los de siempre: .env, claves y credenciales.
- `--clear`: Vacía la lista: la IA lee todo.

