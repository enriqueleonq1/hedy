---
title: "hedy task"
description: "Una tarea desde la terminal: verla, su diff, aceptarla, descartarla, detenerla o seguirla"
sidebar:
  order: 3
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Una tarea desde la terminal: verla, su diff, aceptarla, descartarla, detenerla o seguirla

```sh
hedy task [OPCIONES] <COMANDO>
```

**Subcomandos**

- [`show`](#hedy-task-show): Qué hizo una tarea: estado, cuenta, archivos, sus últimas palabras, tokens y qué sigue
- [`diff`](#hedy-task-diff): Los cambios de una tarea, con colores y paginados como git
- [`accept`](#hedy-task-accept): Acepta los cambios de una tarea: commit, merge en su rama base y borra su copia y su rama
- [`discard`](#hedy-task-discard): Descarta una tarea: borra su copia y su rama
- [`revert`](#hedy-task-revert): Deja archivos de una tarea como están en su rama base; el resto de sus cambios sigue
- [`stop`](#hedy-task-stop): Detiene una tarea en marcha; queda para revisar
- [`prune`](#hedy-task-prune): Borra copias y ramas que dejaron tareas cerradas o que ya no existen; nunca trabajo sin integrar
- [`say`](#hedy-task-say): Le pide algo más a una tarea y la sigue aquí, como hedy do

## hedy task show

Qué hizo una tarea: estado, cuenta, archivos, sus últimas palabras, tokens y qué sigue

```sh
hedy task show [OPCIONES] [TAREA]
```

**Argumentos**

- `[TAREA]`: La tarea: su id corto (de hedy tasks), su id o last (por defecto: la última del proyecto).

## hedy task diff

Los cambios de una tarea, con colores y paginados como git

```sh
hedy task diff [OPCIONES] [TAREA]
```

**Argumentos**

- `[TAREA]`: La tarea: su id corto (de hedy tasks), su id o last (por defecto: la última del proyecto).

**Opciones**

- `--stat`: Solo cuánto cambió cada archivo.
- `--no-pager`: Sin paginador.

## hedy task accept

Acepta los cambios de una tarea: commit, merge en su rama base y borra su copia y su rama

```sh
hedy task accept [OPCIONES] [TAREA]
```

**Argumentos**

- `[TAREA]`: La tarea: su id corto (de hedy tasks), su id o last (por defecto: la última del proyecto).

**Opciones**

- `-m, --message <MENSAJE>`: Mensaje del commit (por defecto, el que propone Hedy).
- `-y, --yes`: Sin preguntar.

```text
Códigos de salida:
  0  aceptada, o la cancelaste
  1  error, o no había cambios que aceptar
  2  necesita algo de ti (un conflicto, tu carpeta en otra rama, confirmar sin terminal): dice qué hacer
```

## hedy task discard

Descarta una tarea: borra su copia y su rama

```sh
hedy task discard [OPCIONES] [TAREA]
```

**Argumentos**

- `[TAREA]`: La tarea: su id corto (de hedy tasks), su id o last (por defecto: la última del proyecto).

**Opciones**

- `-y, --yes`: Sin preguntar.

## hedy task revert

Deja archivos de una tarea como están en su rama base; el resto de sus cambios sigue

```sh
hedy task revert [OPCIONES] <ARCHIVOS>...
```

**Argumentos**

- `<ARCHIVOS>...`: Los archivos, con su ruta en el proyecto (como en hedy task diff --stat).

**Opciones**

- `-t, --task <TAREA>`: La tarea: su id corto (de hedy tasks), su id o last (por defecto: la última del proyecto).
- `-y, --yes`: Sin preguntar.

## hedy task stop

Detiene una tarea en marcha; queda para revisar

```sh
hedy task stop [OPCIONES] [TAREA]
```

**Argumentos**

- `[TAREA]`: La tarea: su id corto (de hedy tasks), su id o last (por defecto: la última del proyecto).

## hedy task prune

Borra copias y ramas que dejaron tareas cerradas o que ya no existen; nunca trabajo sin integrar

```sh
hedy task prune [OPCIONES]
```

**Opciones**

- `-y, --yes`: Sin preguntar.

## hedy task say

Le pide algo más a una tarea y la sigue aquí, como hedy do

```sh
hedy task say [OPCIONES] [TEXTO]...
```

**Argumentos**

- `[TEXTO]...`: Qué más tiene que hacer; antes, la tarea (por defecto, last).

**Opciones**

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

