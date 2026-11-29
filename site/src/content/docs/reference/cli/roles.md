---
title: "hedy roles"
description: "The flows' role library: Hedy's and yours"
sidebar:
  order: 14
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

The flows' role library: Hedy's and yours

```sh
hedy roles [OPTIONS] [COMMAND]
```

**Subcommands**

- [`list`](#hedy-roles-list): List the roles (default)
- [`show`](#hedy-roles-show): Show a role as text
- [`new`](#hedy-roles-new): Create a role by copying another one and open it in your editor
- [`edit`](#hedy-roles-edit): Open a role in your editor; changing one of Hedy's replaces it in this project
- [`remove`](#hedy-roles-remove): Remove one of your roles; if it replaced one of Hedy's, that one comes back
- [`share`](#hedy-roles-share): Share one of your roles with the project's team (admins only)
- [`unshare`](#hedy-roles-unshare): Stop sharing one of the team's roles (admins only)

## hedy roles list

List the roles (default)

```sh
hedy roles list [OPTIONS]
```

## hedy roles show

Show a role as text

```sh
hedy roles show [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Role id (reviewer…).

## hedy roles new

Create a role by copying another one and open it in your editor

```sh
hedy roles new [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: The new role's id: lowercase letters, digits and dashes.

**Options**

- `--from <SOURCE>`: The role to copy (reviewer when not given).
- `--global`: For every project.

## hedy roles edit

Open a role in your editor; changing one of Hedy's replaces it in this project

```sh
hedy roles edit [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Role id.

**Options**

- `--global`: Save it for every project.

## hedy roles remove

Remove one of your roles; if it replaced one of Hedy's, that one comes back

```sh
hedy roles remove [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Role id.

## hedy roles share

Share one of your roles with the project's team (admins only)

```sh
hedy roles share [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Role id.

## hedy roles unshare

Stop sharing one of the team's roles (admins only)

```sh
hedy roles unshare [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Role id.

