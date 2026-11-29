---
title: "hedy do"
description: "Pide algo a una IA con la forma de trabajar del proyecto y lo sigue aquí: corriges el plan o lo apruebas con Enter"
sidebar:
  order: 1
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Pide algo a una IA con la forma de trabajar del proyecto y lo sigue aquí: corriges el plan o lo apruebas con Enter

```sh
hedy do [OPCIONES] [PEDIDO]...
```

**Argumentos**

- `[PEDIDO]...`: Qué tiene que hacer (- o nada con una tubería: de stdin; nada en una terminal: en tu editor); con -c, antes la tarea a seguir (por defecto, last).

**Opciones**

- `-c, --continue`: Sigue una tarea con este pedido, en su misma sesión y copia.
- `--plan`: Esta vez, que proponga un plan y espere tu OK.
- `--direct`: Esta vez, que empiece enseguida, sin plan.
- `-m, --model <MODELO>`: Modelo para esta tarea.
- `-a, --account <CUENTA>`: Cuenta para esta tarea, en todas sus fases (un proyecto protegido solo usa la suya).
- `--permissions <MODO>`: Qué hace sin preguntar, solo para esta tarea (como hedy permissions) [valores posibles: manual, edits, auto].
- `-y, --yes`: Responde sí al plan, a cada permiso y a las aprobaciones de un flujo; lo que Hedy niega solo (archivos bloqueados, fuera de la copia, un proyecto protegido) sigue negado.
- `--json`: Imprime NDJSON: una línea JSON por evento (started, los de la tarea con su kind, ended); las preguntas van a la terminal y los avisos a stderr.

```text
Pregunta en la terminal aunque la salida vaya a otro lado (`| tee log`, `--json | jq`). Sin terminal no responde nada por ti: un plan queda esperando en la app y un permiso detiene la tarea (con --yes, se responden sí).

Códigos de salida:
  0    terminó: lista para revisar, o sin cambios
  1    falló, o se detuvo por un error
  2    espera tu respuesta (plan, permiso o aprobación), o no había terminal para preguntarte
  130  la detuviste (Ctrl+C, Ctrl+D o cerrando la terminal)
```

