---
title: "hedy template"
description: "Plantillas de pedidos para el chat de Hedy, globales o del proyecto"
sidebar:
  order: 15
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Plantillas de pedidos para el chat de Hedy, globales o del proyecto

```sh
hedy template [OPCIONES] [COMANDO]
```

**Subcomandos**

- [`list`](#hedy-template-list): Lista las plantillas del proyecto actual y las globales (por defecto)
- [`add`](#hedy-template-add): Guarda una plantilla; escribe `{nombre}` donde quieras completar algo al usarla
- [`remove`](#hedy-template-remove): Borra una plantilla (los ejemplos se recuperan desde Ajustes)

## hedy template list

Lista las plantillas del proyecto actual y las globales (por defecto)

```sh
hedy template list [OPCIONES]
```

## hedy template add

Guarda una plantilla; escribe `{nombre}` donde quieras completar algo al usarla

```sh
hedy template add [OPCIONES] --text <TEXTO> <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre de la plantilla.

**Opciones**

- `--project`: Solo para el proyecto actual (por defecto, para todos).
- `--text <TEXTO>`: El texto del pedido, p. ej. "Escribe pruebas para {archivo}".

## hedy template remove

Borra una plantilla (los ejemplos se recuperan desde Ajustes)

```sh
hedy template remove [OPCIONES] <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre de la plantilla.

**Opciones**

- `--project`: Borra la del proyecto actual (por defecto, la global).

