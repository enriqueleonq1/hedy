---
title: "Referencia de comandos"
description: "Todos los comandos de hedy, con sus opciones, tal como los muestra su ayuda."
sidebar:
  label: "Resumen"
  order: 0
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Cada página sale de la ayuda del propio `hedy`: es lo mismo que ves con `hedy <comando> --help`, en tu idioma.

```sh
hedy [OPCIONES] [COMANDO]
```

## Día a día

- [`hedy do`](/hedy/es/reference/cli/do/): Pide algo a una IA con la forma de trabajar del proyecto y lo sigue aquí: corriges el plan o lo apruebas con Enter
- [`hedy tasks`](/hedy/es/reference/cli/tasks/): Tareas en curso y recientes, con su id corto; primero las que te necesitan. Dentro de un proyecto, solo las suyas
- [`hedy task`](/hedy/es/reference/cli/task/): Una tarea desde la terminal: verla, su diff, aceptarla, descartarla, detenerla o seguirla
- [`hedy ask`](/hedy/es/reference/cli/ask/): Pregunta rápida desde la terminal; también queda en Hedy → Conversaciones
- [`hedy review`](/hedy/es/reference/cli/review/): Revisa un cambio contra las reglas escritas (tuyas, del proyecto y del equipo); solo avisa, nunca bloquea
- [`hedy commit`](/hedy/es/reference/cli/commit/): Sugiere un mensaje de commit para lo que preparaste (git add) y hace el commit con tu git
- [`hedy run`](/hedy/es/reference/cli/run/): Abre la CLI oficial con la cuenta del proyecto
- [`hedy status`](/hedy/es/reference/cli/status/): Cuentas, su sesión y el proyecto actual
- [`hedy use`](/hedy/es/reference/cli/use/): Asigna una cuenta al proyecto actual (lo registra si es nuevo)

## Proyecto y memoria

- [`hedy new`](/hedy/es/reference/cli/new/): Empieza un proyecto desde cero: crea su carpeta con git y lo registra
- [`hedy memory`](/hedy/es/reference/cli/memory/): Memoria del proyecto: notas aprobadas y propuestas de tus IAs
- [`hedy skills`](/hedy/es/reference/cli/skills/): Habilidades aprendidas: procedimientos que tus IAs proponen y tú apruebas
- [`hedy flow`](/hedy/es/reference/cli/flow/): Flujos: un equipo de IAs que trabaja en una tarea, paso a paso
- [`hedy roles`](/hedy/es/reference/cli/roles/): La biblioteca de roles de los flujos: los de Hedy y los tuyos
- [`hedy template`](/hedy/es/reference/cli/template/): Plantillas de pedidos para el chat de Hedy, globales o del proyecto
- [`hedy permissions`](/hedy/es/reference/cli/permissions/): Qué hacen sin preguntar las tareas nuevas del proyecto actual (sin nada: el modo de ahora)
- [`hedy block`](/hedy/es/reference/cli/block/): Archivos que la IA no lee en el proyecto actual (sin nada: la lista; vacía por defecto, como en Claude Code)
- [`hedy client`](/hedy/es/reference/cli/client/): Para quién es el proyecto actual, para agrupar el uso por cliente

## Cuentas y equipo

- [`hedy account`](/hedy/es/reference/cli/account/): Gestiona cuentas
- [`hedy team`](/hedy/es/reference/cli/team/): La memoria compartida de un equipo, en su propio repo git (por defecto, el estado)
- [`hedy sync`](/hedy/es/reference/cli/sync/): Tu memoria, habilidades, plantillas y temas, iguales en todas tus PCs (por defecto, el estado)

## Diagnóstico y ajustes

- [`hedy doctor`](/hedy/es/reference/cli/doctor/): Revisa las CLIs, las cuentas y Hedy, y avisa si una CLI cambió de versión
- [`hedy usage`](/hedy/es/reference/cli/usage/): Cuánto del plan lleva usado cada cuenta, como /usage en cada CLI
- [`hedy summary`](/hedy/es/reference/cli/summary/): Uso (tokens) por cliente y por proyecto; costo estimado solo de API keys
- [`hedy commands`](/hedy/es/reference/cli/commands/): Los comandos con «/» y las habilidades que tiene una cuenta, según su CLI
- [`hedy config`](/hedy/es/reference/cli/config/): Ajustes (las claves están en `hedy config --help`)
- [`hedy completions`](/hedy/es/reference/cli/completions/): Genera el autocompletado para tu shell (bash, zsh o fish)

## Opciones globales

Valen para todos los comandos.

- `-C, --dir <CARPETA>`: Carpeta desde la que se resuelve el proyecto (por defecto, la actual).
- `-h, --help`: Muestra la ayuda.
- `-V, --version`: Muestra la versión.

```text
Sin subcomando muestra el estado del proyecto actual y qué puedes hacer después.
```

