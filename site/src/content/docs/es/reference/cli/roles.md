---
title: "hedy roles"
description: "La biblioteca de roles de los flujos: los de Hedy y los tuyos"
sidebar:
  order: 14
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

La biblioteca de roles de los flujos: los de Hedy y los tuyos

```sh
hedy roles [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`list`](#hedy-roles-list): Lista los roles (por defecto)
- [`show`](#hedy-roles-show): Muestra un rol como texto
- [`new`](#hedy-roles-new): Crea un rol copiando otro y lo abre en tu editor
- [`edit`](#hedy-roles-edit): Abre un rol en tu editor; cambiar uno de Hedy lo reemplaza en este proyecto
- [`remove`](#hedy-roles-remove): Quita un rol tuyo; si reemplazaba uno de Hedy, ese vuelve
- [`share`](#hedy-roles-share): Comparte un rol tuyo con el equipo del proyecto (solo admins)
- [`unshare`](#hedy-roles-unshare): Deja de compartir un rol del equipo (solo admins)

## hedy roles list

Lista los roles (por defecto)

```sh
hedy roles list [OPCIONES]
```

## hedy roles show

Muestra un rol como texto

```sh
hedy roles show [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id del rol (reviewer…).

## hedy roles new

Crea un rol copiando otro y lo abre en tu editor

```sh
hedy roles new [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id del rol nuevo: minúsculas, números y guiones.

**Opciones**

- `--from <ORIGEN>`: El rol que copiar (reviewer si no lo dices).
- `--global`: Para todos los proyectos.

## hedy roles edit

Abre un rol en tu editor; cambiar uno de Hedy lo reemplaza en este proyecto

```sh
hedy roles edit [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id del rol.

**Opciones**

- `--global`: Guardarlo para todos los proyectos.

## hedy roles remove

Quita un rol tuyo; si reemplazaba uno de Hedy, ese vuelve

```sh
hedy roles remove [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id del rol.

## hedy roles share

Comparte un rol tuyo con el equipo del proyecto (solo admins)

```sh
hedy roles share [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id del rol.

## hedy roles unshare

Deja de compartir un rol del equipo (solo admins)

```sh
hedy roles unshare [OPCIONES] <ID>
```

**Argumentos**

- `<ID>`: Id del rol.

