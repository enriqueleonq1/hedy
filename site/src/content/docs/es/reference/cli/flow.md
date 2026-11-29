---
title: "hedy flow"
description: "Flujos: un equipo de IAs que trabaja en una tarea, paso a paso"
sidebar:
  order: 13
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Flujos: un equipo de IAs que trabaja en una tarea, paso a paso

```sh
hedy flow [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`list`](#hedy-flow-list): Lista las plantillas de Hedy y los flujos del proyecto actual y globales (por defecto)
- [`show`](#hedy-flow-show): Muestra un flujo como texto, por su nombre o su clave
- [`run`](#hedy-flow-run): Lanza un flujo con un pedido y lo sigue aquí: te pregunta las aprobaciones y los permisos
- [`new`](#hedy-flow-new): Crea un flujo del proyecto copiando otro (una plantilla por defecto); luego `hedy flow edit`
- [`edit`](#hedy-flow-edit): Abre un flujo como texto en tu editor ($EDITOR) y lo guarda si sigue siendo válido
- [`import`](#hedy-flow-import): Guarda como tuyo un flujo escrito como texto (lo que imprime `hedy flow show`); empieza a mano
- [`default`](#hedy-flow-default): El flujo con el que empiezan las tareas de «Cambiar código» de este proyecto (sin nombre: lo muestra)
- [`share`](#hedy-flow-share): Comparte un flujo tuyo con el equipo del proyecto (solo admins); llega en la próxima sincronización
- [`unshare`](#hedy-flow-unshare): Deja de compartir un flujo del equipo (solo admins)
- [`allow`](#hedy-flow-allow): Permite en este PC el comando de tests de un flujo del equipo

## hedy flow list

Lista las plantillas de Hedy y los flujos del proyecto actual y globales (por defecto)

```sh
hedy flow list [OPCIONES]
```

## hedy flow show

Muestra un flujo como texto, por su nombre o su clave

```sh
hedy flow show [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre o clave del flujo (essential, fix-loop…).

## hedy flow run

Lanza un flujo con un pedido y lo sigue aquí: te pregunta las aprobaciones y los permisos

```sh
hedy flow run [OPCIONES] <NOMBRE> [PEDIDO]
```

**Argumentos**

- `<NOMBRE>`: Nombre o clave del flujo (essential, fix-loop…).
- `[PEDIDO]`: Qué tiene que hacer el equipo (- o nada: de stdin o de tu editor, como hedy do).

**Opciones**

- `-m, --model <MODELO>`: Modelo para los roles que no tienen uno propio.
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

## hedy flow new

Crea un flujo del proyecto copiando otro (una plantilla por defecto); luego `hedy flow edit`

```sh
hedy flow new [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre del flujo nuevo.

**Opciones**

- `--from <ORIGEN>`: El flujo o plantilla que copiar (essential si no lo dices).
- `--global`: Para todos los proyectos.

## hedy flow edit

Abre un flujo como texto en tu editor ($EDITOR) y lo guarda si sigue siendo válido

```sh
hedy flow edit [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre o clave del flujo.

## hedy flow import

Guarda como tuyo un flujo escrito como texto (lo que imprime `hedy flow show`); empieza a mano

```sh
hedy flow import [OPCIONES] <ARCHIVO>
```

**Argumentos**

- `<ARCHIVO>`: El archivo con el flujo.

**Opciones**

- `--global`: Para todos los proyectos.
- `--replace`: Cambia tu flujo con el mismo nombre, si lo hay.

## hedy flow default

El flujo con el que empiezan las tareas de «Cambiar código» de este proyecto (sin nombre: lo muestra)

```sh
hedy flow default [OPCIONES] [NOMBRE]
```

**Argumentos**

- `[NOMBRE]`: Nombre o clave del flujo (essential, approval…).

**Opciones**

- `--clear`: Vuelve a una sola IA, sin flujo.

## hedy flow share

Comparte un flujo tuyo con el equipo del proyecto (solo admins); llega en la próxima sincronización

```sh
hedy flow share [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre o clave del flujo.

## hedy flow unshare

Deja de compartir un flujo del equipo (solo admins)

```sh
hedy flow unshare [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre del flujo del equipo.

## hedy flow allow

Permite en este PC el comando de tests de un flujo del equipo

```sh
hedy flow allow [OPCIONES] <COMANDO>
```

**Argumentos**

- `<COMANDO>`: El comando, tal cual.

