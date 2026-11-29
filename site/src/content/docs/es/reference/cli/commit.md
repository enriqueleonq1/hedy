---
title: "hedy commit"
description: "Sugiere un mensaje de commit para lo que preparaste (git add) y hace el commit con tu git"
sidebar:
  order: 6
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Sugiere un mensaje de commit para lo que preparaste (git add) y hace el commit con tu git

```sh
hedy commit [OPCIONES]
```

**Opciones**

- `-a, --account <CUENTA>`: Cuenta que escribe el mensaje (por defecto, la del proyecto o la predeterminada).
- `-m, --model <MODELO>`: Modelo a usar (por defecto, el de la cuenta).
- `--print`: Solo imprime el mensaje: git commit -m "$(hedy commit --print)".
- `-y, --yes`: Hace el commit sin preguntar.

