---
title: "hedy ask"
description: "Pregunta rápida desde la terminal; también queda en Hedy → Conversaciones"
sidebar:
  order: 4
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Pregunta rápida desde la terminal; también queda en Hedy → Conversaciones

```sh
hedy ask [OPCIONES] [PREGUNTA]...
```

**Argumentos**

- `[PREGUNTA]...`: La pregunta (las palabras se unen con espacios); con «-», o sin pregunta y con una tubería, se lee de la entrada.

**Opciones**

- `-a, --account <CUENTA>`: Cuenta a usar (por defecto, la predeterminada; Hedy nunca elige otra).
- `-m, --model <MODELO>`: Modelo, p. ej. fable, opus, sonnet o haiku con Claude.
- `-r, --research`: Investiga (también en la web) y cita las fuentes, en vez de solo responder.
- `-c, --continue <ID>`: Sigue la conversación más reciente, o la indicada con --continue=&lt;ID>.
- `--json`: Al terminar, imprime la respuesta como JSON (id, title, account, answer).

```text
Ejemplos:
  hedy ask "¿qué hace esta regex: ^\d{3}$?"
  git diff | hedy ask -m sonnet
  hedy ask -c "¿y en Python?"
  hedy ask --json "resume este error" > respuesta.json
```

