---
title: "hedy sync"
description: "Tu memoria, habilidades, plantillas y temas, iguales en todas tus PCs (por defecto, el estado)"
sidebar:
  order: 21
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Tu memoria, habilidades, plantillas y temas, iguales en todas tus PCs (por defecto, el estado)

```sh
hedy sync [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`status`](#hedy-sync-status): Dónde sincroniza, tus PCs y los conflictos
- [`setup`](#hedy-sync-setup): Configura la sincronización con un repo git privado y vacío, y muestra tu clave de recuperación
- [`join`](#hedy-sync-join): Suma esta PC con tu clave de recuperación
- [`now`](#hedy-sync-now): Sincroniza ahora
- [`conflicts`](#hedy-sync-conflicts): Notas y habilidades editadas a la vez en dos PCs
- [`resolve`](#hedy-sync-resolve): Resuelve un conflicto
- [`owner`](#hedy-sync-owner): Tus respuestas sobre los dueños de repos (o una respuesta nueva)
- [`project`](#hedy-sync-project): Dónde vive la memoria del proyecto actual (o cámbialo)
- [`remove`](#hedy-sync-remove): Quita otra PC: no podrá leer lo que guardes desde ahora
- [`leave`](#hedy-sync-leave): Deja de sincronizar en esta PC (tus notas se quedan)

## hedy sync status

Dónde sincroniza, tus PCs y los conflictos

```sh
hedy sync status [OPCIONES]
```

## hedy sync setup

Configura la sincronización con un repo git privado y vacío, y muestra tu clave de recuperación

```sh
hedy sync setup [OPCIONES] <DIRECCIÓN>
```

**Argumentos**

- `<DIRECCIÓN>`: Dirección del repo (GitHub, GitLab, Bitbucket o tu propio servidor).

**Opciones**

- `--name <NOMBRE>`: Nombre de esta PC (por defecto, el del equipo).

## hedy sync join

Suma esta PC con tu clave de recuperación

```sh
hedy sync join [OPCIONES] <DIRECCIÓN>
```

**Argumentos**

- `<DIRECCIÓN>`: Dirección del repo que ya usas en otra PC.

**Opciones**

- `--name <NOMBRE>`: Nombre de esta PC (por defecto, el del equipo).

## hedy sync now

Sincroniza ahora

```sh
hedy sync now [OPCIONES]
```

## hedy sync conflicts

Notas y habilidades editadas a la vez en dos PCs

```sh
hedy sync conflicts [OPCIONES]
```

## hedy sync resolve

Resuelve un conflicto

```sh
hedy sync resolve [OPCIONES] <--keep|--other> <ID>
```

**Argumentos**

- `<ID>`: El número que muestra `hedy sync conflicts`.

**Opciones**

- `--keep`: Quédate con la versión en uso.
- `--other`: Usa la otra versión.

## hedy sync owner

Tus respuestas sobre los dueños de repos (o una respuesta nueva)

```sh
hedy sync owner [OPCIONES] [DUEÑO]
```

**Argumentos**

- `[DUEÑO]`: Dueño con su servidor, p. ej. github.com/empresa-org.

**Opciones**

- `--mine`: Su memoria es solo tuya: se sincroniza.
- `--shared`: Es de un grupo (empresa, cliente, comunidad): no sale de esta PC.
- `--forget`: Olvida la respuesta: sus proyectos vuelven a preguntar.

## hedy sync project

Dónde vive la memoria del proyecto actual (o cámbialo)

```sh
hedy sync project [OPCIONES]
```

**Opciones**

- `--personal`: Personal: se sincroniza con todas tus PCs.
- `--local`: Solo en esta PC.
- `--shared <DUEÑO>`: Compartida con un grupo, p. ej. github.com/empresa-org.
- `--follow`: Según el dueño de su repo otra vez.

## hedy sync remove

Quita otra PC: no podrá leer lo que guardes desde ahora

```sh
hedy sync remove [OPCIONES] <PC>
```

**Argumentos**

- `<PC>`: Su nombre o su id (`hedy sync` los muestra).

**Opciones**

- `-y, --yes`: Sin preguntar.

## hedy sync leave

Deja de sincronizar en esta PC (tus notas se quedan)

```sh
hedy sync leave [OPCIONES]
```

**Opciones**

- `-y, --yes`: Sin preguntar.

