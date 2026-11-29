---
title: "hedy memory"
description: "Memoria del proyecto: notas aprobadas y propuestas de tus IAs"
sidebar:
  order: 11
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Memoria del proyecto: notas aprobadas y propuestas de tus IAs

```sh
hedy memory [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`list`](#hedy-memory-list): Lista las notas aprobadas y las propuestas, con sus temas (por defecto)
- [`add`](#hedy-memory-add): Escribe una nota tuya: queda aprobada y tus IAs la leen desde la próxima tarea
- [`ask`](#hedy-memory-ask): Pregunta a tu memoria: responde solo con lo escrito y cita cada nota
- [`approve`](#hedy-memory-approve): Aprueba una propuesta; si cambia una nota con el mismo tema, la reemplaza
- [`reject`](#hedy-memory-reject): Rechaza una propuesta: se borra y nada más cambia

## hedy memory list

Lista las notas aprobadas y las propuestas, con sus temas (por defecto)

```sh
hedy memory list [OPCIONES]
```

## hedy memory add

Escribe una nota tuya: queda aprobada y tus IAs la leen desde la próxima tarea

```sh
hedy memory add [OPCIONES] <TEXTO>...
```

**Argumentos**

- `<TEXTO>...`: Texto de la nota.

**Opciones**

- `--kind <TIPO>`: Qué es: una decisión, una convención, una regla o una preferencia [por defecto: decision] [valores posibles: decision, convention, rule, preference].
- `--project`: Para el proyecto actual (por defecto dentro de uno).
- `--global`: Para todos tus proyectos.

## hedy memory ask

Pregunta a tu memoria: responde solo con lo escrito y cita cada nota

```sh
hedy memory ask [OPCIONES] <PREGUNTA>...
```

**Argumentos**

- `<PREGUNTA>...`: La pregunta.

**Opciones**

- `--team <EQUIPO>`: Solo la memoria de ese equipo (por su nombre).
- `--all`: Toda tu memoria: tus notas, las de tus proyectos y las de tus equipos (por defecto fuera de un proyecto).
- `--code`: Búscalo en el código del proyecto y propone la nota que lo habría respondido.
- `-a, --account <CUENTA>`: Cuenta que responde (por defecto, la del proyecto).
- `-m, --model <MODELO>`: Modelo que responde.
- `--json`: Respuesta y fuentes en JSON, para scripts.

## hedy memory approve

Aprueba una propuesta; si cambia una nota con el mismo tema, la reemplaza

```sh
hedy memory approve [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Número de la propuesta (mira `hedy memory list`).

## hedy memory reject

Rechaza una propuesta: se borra y nada más cambia

```sh
hedy memory reject [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Número de la propuesta (mira `hedy memory list`).

