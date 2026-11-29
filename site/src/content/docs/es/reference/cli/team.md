---
title: "hedy team"
description: "La memoria compartida de un equipo, en su propio repo git (por defecto, el estado)"
sidebar:
  order: 20
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

La memoria compartida de un equipo, en su propio repo git (por defecto, el estado)

```sh
hedy team [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`status`](#hedy-team-status): Personas, invitaciones y lo que espera revisión
- [`create`](#hedy-team-create): Crea un equipo en un repo git privado y vacío; eres su admin
- [`invite`](#hedy-team-invite): Crea un código que sirve una vez, por 48 horas
- [`join`](#hedy-team-join): Entra a un equipo con una invitación (el código se pregunta sin mostrarlo, o se lee de la entrada)
- [`now`](#hedy-team-now): Sincroniza el equipo ahora (o mira si ya te dejaron entrar)
- [`link`](#hedy-team-link): La memoria del proyecto actual pasa a ser del equipo
- [`notes`](#hedy-team-notes): Las notas del equipo
- [`add`](#hedy-team-add): Agrega una nota del equipo al proyecto actual
- [`publish`](#hedy-team-publish): Pasa una nota de esta PC (`hedy memory` las lista) al equipo
- [`review`](#hedy-team-review): Las sugerencias, o acepta o rechaza una
- [`role`](#hedy-team-role): Cambia el rol de una persona (admins)
- [`remove`](#hedy-team-remove): Quita a una persona del equipo (admins), o una PC
- [`rename`](#hedy-team-rename): Cambia el nombre del equipo, o el de una persona (admins)
- [`leave`](#hedy-team-leave): Sal del equipo en esta PC

## hedy team status

Personas, invitaciones y lo que espera revisión

```sh
hedy team status [OPCIONES]
```

## hedy team create

Crea un equipo en un repo git privado y vacío; eres su admin

```sh
hedy team create [OPCIONES] --name <NOMBRE> <DIRECCIÓN>
```

**Argumentos**

- `<DIRECCIÓN>`: Dirección del repo.

**Opciones**

- `--name <NOMBRE>`: Nombre del equipo.
- `--me <NOMBRE>`: Tu nombre en el equipo.
- `--pc <PC>`: Nombre de esta PC (por defecto, el de la máquina).

## hedy team invite

Crea un código que sirve una vez, por 48 horas

```sh
hedy team invite [OPCIONES]
```

**Opciones**

- `--admin`: La persona entra como admin.
- `--mine`: Para otra PC tuya.
- `--cancel <NÚMERO>`: Cancela la invitación con ese número.

## hedy team join

Entra a un equipo con una invitación (el código se pregunta sin mostrarlo, o se lee de la entrada)

```sh
hedy team join [OPCIONES] <DIRECCIÓN>
```

**Argumentos**

- `<DIRECCIÓN>`: Dirección del repo del equipo.

**Opciones**

- `--me <NOMBRE>`: Tu nombre en el equipo.
- `--pc <PC>`: Nombre de esta PC (por defecto, el de la máquina).

## hedy team now

Sincroniza el equipo ahora (o mira si ya te dejaron entrar)

```sh
hedy team now [OPCIONES]
```

## hedy team link

La memoria del proyecto actual pasa a ser del equipo

```sh
hedy team link [OPCIONES]
```

## hedy team notes

Las notas del equipo

```sh
hedy team notes [OPCIONES]
```

## hedy team add

Agrega una nota del equipo al proyecto actual

```sh
hedy team add [OPCIONES] <TEXTO>...
```

**Argumentos**

- `<TEXTO>...`: Texto de la nota.

**Opciones**

- `--everyone`: A la capa Equipo (siempre en el contexto; la de un miembro es una sugerencia).
- `--category <CATEGORÍA>`: decision, convention, rule o preference [por defecto: convention].

## hedy team publish

Pasa una nota de esta PC (`hedy memory` las lista) al equipo

```sh
hedy team publish [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id de la nota.

**Opciones**

- `--everyone`: A la capa Equipo.

## hedy team review

Las sugerencias, o acepta o rechaza una

```sh
hedy team review [OPCIONES] [ID]
```

**Argumentos**

- `[ID]`: La sugerencia (el final de su id).

**Opciones**

- `--accept`: Acéptala.
- `--reject`: Recházala.
- `-y, --yes`: Acepta sin mostrarla ni preguntar.

## hedy team role

Cambia el rol de una persona (admins)

```sh
hedy team role [OPCIONES] <--admin|--member> <PERSONA>
```

**Argumentos**

- `<PERSONA>`: Su nombre o el comienzo de su id.

**Opciones**

- `--admin`: Admin.
- `--member`: Miembro.

## hedy team remove

Quita a una persona del equipo (admins), o una PC

```sh
hedy team remove [OPCIONES] <QUIÉN>
```

**Argumentos**

- `<QUIÉN>`: Su nombre o su id.

**Opciones**

- `--pc`: Es una PC, no una persona.
- `-y, --yes`: Sin preguntar.

## hedy team rename

Cambia el nombre del equipo, o el de una persona (admins)

```sh
hedy team rename [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: El nombre nuevo.

**Opciones**

- `--person <PERSONA>`: La persona (su nombre o id).

## hedy team leave

Sal del equipo en esta PC

```sh
hedy team leave [OPCIONES]
```

**Opciones**

- `-y, --yes`: Sin preguntar.
- `--here`: Solo olvida el equipo en esta PC, sin pedir salir (un admin la quita después).

