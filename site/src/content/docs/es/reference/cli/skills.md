---
title: "hedy skills"
description: "Habilidades aprendidas: procedimientos que tus IAs proponen y tú apruebas"
sidebar:
  order: 12
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Habilidades aprendidas: procedimientos que tus IAs proponen y tú apruebas

```sh
hedy skills [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`list`](#hedy-skills-list): Lista las habilidades aprobadas y las propuestas (por defecto)
- [`show`](#hedy-skills-show): Muestra una habilidad completa y sus actualizaciones propuestas
- [`approve`](#hedy-skills-approve): Aprueba una propuesta y la pone a disposición de tus IAs dentro de Hedy
- [`reject`](#hedy-skills-reject): Rechaza una propuesta: se borra y nada más cambia
- [`remove`](#hedy-skills-remove): Borra una habilidad y los archivos que Hedy escribió para ella
- [`import`](#hedy-skills-import): Importa habilidades de archivos SKILL.md: primero muestra qué entra y qué no, y por qué
- [`try`](#hedy-skills-try): Prueba una habilidad en tareas reales: cada una dos veces, con y sin ella, en copias aparte; gasta tokens
- [`check`](#hedy-skills-check): ¿Ayuda o estorba? Lo que mide Hedy de una habilidad aprobada y lo que ve la IA contra tus notas
- [`export`](#hedy-skills-export): Exporta las habilidades aprobadas como archivos SKILL.md, el formato que lee cada CLI; nunca reemplaza un archivo

## hedy skills list

Lista las habilidades aprobadas y las propuestas (por defecto)

```sh
hedy skills list [OPCIONES]
```

## hedy skills show

Muestra una habilidad completa y sus actualizaciones propuestas

```sh
hedy skills show [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre de la habilidad (mira `hedy skills list`).

## hedy skills approve

Aprueba una propuesta y la pone a disposición de tus IAs dentro de Hedy

```sh
hedy skills approve [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Número de la propuesta (mira `hedy skills list`).

## hedy skills reject

Rechaza una propuesta: se borra y nada más cambia

```sh
hedy skills reject [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Número de la propuesta (mira `hedy skills list`).

## hedy skills remove

Borra una habilidad y los archivos que Hedy escribió para ella

```sh
hedy skills remove [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre de la habilidad.

## hedy skills import

Importa habilidades de archivos SKILL.md: primero muestra qué entra y qué no, y por qué

```sh
hedy skills import [OPCIONES] <RUTA>
```

**Argumentos**

- `<RUTA>`: Un SKILL.md, la carpeta de una habilidad, una carpeta de habilidades (como ~/.claude/skills) o un proyecto.

**Opciones**

- `--global`: Para todos los proyectos.
- `--replace`: Actualiza tus habilidades aprobadas con el mismo nombre.
- `-y, --yes`: Sin preguntar.
- `--review`: Que la IA revise cada una contra tus notas, aunque sean muchas (una petición por habilidad).
- `--no-review`: Sin la revisión de la IA: solo lo que mide Hedy, sin gastar tokens.
- `-a, --account <CUENTA>`: Cuenta que revisa (por defecto, la del proyecto).
- `-m, --model <MODELO>`: Modelo que revisa.

## hedy skills try

Prueba una habilidad en tareas reales: cada una dos veces, con y sin ella, en copias aparte; gasta tokens

```sh
hedy skills try [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre de la habilidad.

**Opciones**

- `--task <TAREA>`: Una tarea de prueba (hasta 3); sin ninguna, la IA propone.
- `--check <COMANDO>`: Comando que Hedy corre en cada copia para ver si acierta (por defecto, los tests del proyecto).
- `-y, --yes`: Sin preguntar (solo con --task y --check).
- `-a, --account <CUENTA>`: Cuenta que propone las tareas (las tareas usan las del proyecto).
- `-m, --model <MODELO>`: Modelo de las tareas.

## hedy skills check

¿Ayuda o estorba? Lo que mide Hedy de una habilidad aprobada y lo que ve la IA contra tus notas

```sh
hedy skills check [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre de la habilidad.

**Opciones**

- `--no-review`: Sin la revisión de la IA: solo lo que mide Hedy, sin gastar tokens.
- `-a, --account <CUENTA>`: Cuenta que revisa (por defecto, la del proyecto).
- `-m, --model <MODELO>`: Modelo que revisa.

## hedy skills export

Exporta las habilidades aprobadas como archivos SKILL.md, el formato que lee cada CLI; nunca reemplaza un archivo

```sh
hedy skills export [OPCIONES] --to <CARPETA> [NOMBRES]...
```

**Argumentos**

- `[NOMBRES]...`: Las habilidades que exportar (todas si no pones ninguna).

**Opciones**

- `--to <CARPETA>`: Carpeta donde escribirlas: &lt;carpeta>/&lt;nombre>/SKILL.md.

