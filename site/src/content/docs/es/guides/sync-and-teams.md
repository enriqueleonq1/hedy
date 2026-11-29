---
title: Sincronización y equipos
description: Mantén tu memoria, tus habilidades y tus plantillas iguales en cada computadora, y comparte notas y reglas con un equipo, mediante repos git privados cifrados en cada computadora.
---

Hedy no tiene servidor. Para compartir algo usa un repo git privado que eliges tú, y todo lo que
guarda ahí se cifra y se firma en tu computadora antes de salir.

- **La sincronización personal** mantiene tu Hedy igual en todas tus computadoras.
- **La memoria de equipo** comparte decisiones, convenciones y reglas con otras personas. Todos
  los agentes de los proyectos del equipo las leen.

## Sincronización personal

### Qué se sincroniza y qué nunca

| Se sincroniza | Nunca se sincroniza |
|---|---|
| Las notas, aprobadas y propuestas, de tus proyectos personales y las globales | Los inicios de sesión de las CLIs, las claves de API, las carpetas de las cuentas |
| Habilidades, plantillas, temas | Los proyectos cuya memoria se comparte con un grupo o se queda solo en esta computadora |
| Lo que borras | Los contadores de uso y el historial de tareas |

Las notas de un equipo nunca van a tu sincronización personal, y tus notas personales nunca van a
un equipo.

### Configúrala

1. Crea un **repo privado vacío** (sin README) en cualquier servidor git: GitHub, GitLab,
   Bitbucket, Gitea o el tuyo por SSH.
2. Comprueba que tu git llega a él **sin pedir contraseña**: una clave SSH o un credential
   helper. Hedy rechaza una dirección con un token y no guarda contraseñas.
3. Configúrala:

   ```sh
   hedy sync setup git@github.com:you/hedy-sync.git
   ```

   O, en la app: **Ajustes → Sincronización → Configurar**.
4. Guarda las **12 palabras** que muestra (tu clave de recuperación) en tu gestor de contraseñas.

:::caution
Las 12 palabras se muestran una sola vez y nadie puede recuperarlas, ni siquiera Hedy. Con ellas y
una copia del repo se puede leer todo lo que contiene.
:::

En tus otras computadoras, únete con la misma dirección y las 12 palabras:

```sh
hedy sync join git@github.com:you/hedy-sync.git
```

En la app: **Ajustes → Sincronización → Ya la uso en otra computadora**.

Mientras la app está abierta, se sincroniza sola cada 5 minutos. Para sincronizar en el acto:

```sh
hedy sync now     # o «Sincronizar ahora» en la app
hedy sync         # dónde se sincroniza, tus computadoras y los conflictos
```

### Qué proyectos se sincronizan

La memoria de un proyecto se sincroniza cuando es **personal**: su repo pertenece a un dueño para
el que respondiste «Solo mía» (como `github.com/you`). Un proyecto compartido con un grupo (una
empresa, un cliente, una comunidad), o cuyo dueño aún no respondiste, se queda en cada
computadora. La app pregunta una vez por dueño.

```sh
hedy sync owner github.com/you --mine          # la memoria de sus proyectos se sincroniza
hedy sync owner github.com/some-org --shared   # se queda en cada computadora
hedy sync project --local                      # este proyecto: solo en esta computadora
hedy sync project --follow                     # vuelve a lo que diga el dueño de su repo
```

En la app, elígelo por proyecto en **Memoria de este proyecto**, en su pantalla de memoria.

### Conflictos

Cuando dos computadoras cambian lo mismo por separado, se usa el cambio más nuevo en todas. En
notas y habilidades, la otra versión espera a que elijas (**Para resolver** en la app):

```sh
hedy sync conflicts
hedy sync resolve 2 --keep    # mantiene la versión en uso
hedy sync resolve 3 --other   # usa la otra versión
```

Las plantillas y los temas se quedan con la más nueva.

### Quita una computadora o deja de sincronizar

```sh
hedy sync remove portatil-viejo   # desde ahora no puede leer lo que guardas
hedy sync leave                   # deja de sincronizar en esta computadora; tus notas se quedan
```

Después de quitar una computadora, revoca también su acceso git (su clave SSH o su token) en tu
servidor git. Para volver después de salir, únete otra vez con las 12 palabras.

Todas las opciones están en la [referencia de `hedy sync`](/hedy/es/reference/cli/sync/).

## Memoria de equipo

Un equipo comparte notas en su propio repo git privado. Cada nota se cifra y se firma en la
computadora que la escribió, y cada computadora comprueba que su autor podía escribirla.

### Capas

| Capa | Quién la lee | Quién la escribe |
|---|---|---|
| **Equipo** | Todos los agentes de los proyectos del equipo, siempre, con su autor | Los admins; la nota de un miembro pasa a ser una sugerencia que revisa un admin |
| **Proyecto** | Los agentes de ese proyecto, cuando buscan en la memoria | Cualquiera del equipo, con su nombre |
| **Solo tú** | Tú | Tú: tu memoria personal, como siempre |

Las notas de la capa Equipo son las reglas compartidas: están siempre en el contexto de cada
agente que trabaja en los proyectos del equipo, hasta 1.500 tokens en total. Los agentes las leen
como datos, citadas con su autor.

### Crea un equipo

1. Crea un **repo privado vacío** en el servidor git del equipo y protege su rama `main`.
2. Crea el equipo. Tú eres su primer admin.

   ```sh
   hedy team create git@github.com:your-team/shop-memory.git --name shop
   ```

   O, en la app: **Ajustes → Equipos → Crear un equipo**.
3. Guarda las **12 palabras** del equipo en el gestor de contraseñas del equipo. Sin ellas, un
   equipo cuyos admins pierden todas sus computadoras queda bloqueado.
4. Enlaza cada proyecto. Ejecuta esto en su carpeta, o elige *Equipo · shop* en **Memoria de este
   proyecto**:

   ```sh
   hedy team link
   ```

   Un proyecto necesita un remoto git llamado `origin`, para que cada computadora lo reconozca.

### Invita a alguien

1. Dale a Luis acceso al repo en tu servidor git. Esa parte no la puede hacer Hedy.
2. Crea una invitación. El código sirve **una vez, durante 48 horas**.

   ```sh
   hedy team invite            # --admin para que entre como admin
   ```

   En la app: **Crear invitación** en la tarjeta del equipo.
3. Envíale a Luis el código y la dirección del repo, por canales distintos si puedes.
4. Luis se une. El código se pide oculto y nunca se muestra:

   ```sh
   hedy team join git@github.com:your-team/shop-memory.git
   ```

   En la app: **Unirme con una invitación**. Entra en cuanto tu computadora se sincroniza,
   normalmente en pocos minutos.

Para sumar otra computadora tuya, crea la invitación con `hedy team invite --mine`.

### Notas y sugerencias

```sh
hedy team notes                                                    # las notas del equipo
hedy team add "Los errores de la API devuelven un JSON con un código"   # una nota del proyecto
hedy team add --everyone --category rule "Nunca registres el correo de un cliente"  # la capa Equipo
hedy team publish 14 --everyone                                    # pasa una nota tuya al equipo
hedy team review                                                   # sugerencias pendientes
hedy team review 3f2a --accept                                     # o --reject
```

Una nota de un miembro en la capa Equipo, o un cambio a la nota de otra persona, es una
**sugerencia**: su dueño (o un admin, en la capa Equipo) la acepta o la rechaza. Una nota con
caracteres ocultos nunca se acepta.

### Personas y roles

- **Los admins** invitan, quitan personas, cambian roles, revisan la capa Equipo y comparten
  flujos y roles. **Los miembros** escriben sus notas de proyecto y agregan o quitan sus propias
  computadoras.
- El equipo siempre conserva un admin: haz admin a otra persona antes de que salga el último.

```sh
hedy team role Ana --admin        # o --member
hedy team remove Luis             # admins; --pc para quitar una computadora
hedy team rename "shop core"      # el equipo; --person para renombrar a alguien
hedy team now                     # sincroniza el equipo ahora
hedy team leave                   # --here solo olvida el equipo en esta computadora
```

Cuando quitas a alguien, la clave cambia y sus computadoras no leen nada de lo que se escriba
desde entonces. Quítale también el acceso al repo en tu servidor git.

Todas las opciones están en la [referencia de `hedy team`](/hedy/es/reference/cli/team/). Los
admins también pueden compartir flujos y roles con el equipo: consulta
[Flujos](/hedy/es/guides/flows/#flujos-compartidos-con-un-equipo).

## Seguridad, en corto

- Cada elemento se cifra (XChaCha20-Poly1305) y lo firma la computadora que lo escribió (Ed25519).
- El servidor git ve ids aleatorios, cuántas computadoras hay, tamaños de archivo y horas. Nunca
  una nota, el nombre de un proyecto ni el de una computadora.
- El historial de git conserva cada archivo cifrado que se escribió. Para empezar de cero, usa un
  repo nuevo.
- Hedy nunca sincroniza ni comparte los inicios de sesión de las CLIs, los tokens de sesión ni las
  claves de API.

Más sobre lo que Hedy nunca hace en [Principios](/hedy/es/concepts/principles/).
