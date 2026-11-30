---
title: Flujos con varias IAs
description: Lleva una tarea por un equipo de roles de IA, con los tests como filtro, un revisor y tu aprobación, desde la app o la terminal.
---

Un flujo es un equipo de IAs que trabaja en una tarea, paso a paso. Un programador escribe el
código, los tests deciden si funciona, un revisor da su veredicto y tú apruebas. Cada paso puede
usar su propia cuenta y su propio modelo.

![Flujos: arquitecto, programador, tests, revisor y tu aprobación en un lienzo](../../../../assets/es/flows.png)

Por defecto, una tarea usa una sola IA, que suele ser la forma más barata de resolverla. Elige un
flujo cuando quieras lo que aporta: tests que deben pasar, una segunda mirada o tu visto bueno a
mitad del camino.

## Ejecuta un flujo

Desde la terminal, dentro de un proyecto:

```sh
hedy flow run essential "Agrega un campo de código de descuento al pago"
```

Hedy sigue el flujo ahí mismo: el inicio de cada rol, cada comprobación y el final. Te pregunta
las aprobaciones, el plan y los permisos a medida que llegan. Al terminar, los cambios esperan tu
revisión como en cualquier tarea.

En la app, abre la pestaña **Flujos** de un proyecto, elige un flujo y pulsa **Ejecutar**. O, al
escribir una tarea nueva, elige un flujo bajo **Cambiar código** («O con un flujo de varias IAs»)
en vez de una sola IA.

## De qué está hecho un flujo

| Paso | Qué hace |
|---|---|
| **Rol** | Una IA con sus instrucciones, como Programador o Revisor |
| **Condición** | Una comprobación que decide a dónde seguir: pasan los tests, los cambios cumplen tus reglas o la revisión aprueba |
| **En paralelo** | Varios roles de solo lectura sobre el mismo trabajo, como un revisor y uno de seguridad |
| **Tu aprobación** | El flujo te espera: **Aprobar** sigue; pedir cambios lo devuelve con lo que escribiste |
| **Inicio** y **Final** | Dónde empieza y dónde quedan los cambios para tu revisión |

### Vueltas atrás y su máximo

Una condición que falla devuelve el trabajo a un rol anterior, con lo que salió mal: las últimas
líneas de los tests que fallan o la revisión. Cada vuelta atrás tiene un **máximo de vueltas**,
de 1 a 10. En el lienzo se lee, por ejemplo, «fallan · máx. 2».

Cuando se acaban las vueltas, el flujo se detiene y deja los cambios para tu revisión. Acéptalos,
descártalos o pide **Una vuelta más**.

### Los tests corren aislados

Una condición de tests corre el comando de tests del proyecto (o el que indique el flujo) en la
copia de la tarea, aislado: sin red, con el sistema en solo lectura y solo la copia con permiso de
escritura. En Linux usa bubblewrap; si falta, el flujo se detiene y te pide instalarlo.

## Las plantillas de Hedy

| Plantilla | Clave | Qué hace |
|---|---|---|
| **Esencial** | `essential` | Recomendada, ligera. Un programador escribe primero los tests del pedido y luego el código; los tests son el filtro (vuelve hasta 2 veces). |
| **Revisión acotada** | `focused-review` | Media. Como Esencial, más un revisor que solo devuelve el trabajo si hay un error concreto. |

```sh
hedy flow list            # las plantillas de Hedy, los flujos del proyecto y los globales
hedy flow show essential  # un flujo como texto
```

Un flujo como texto se ve así:

```yaml
name: Revisión acotada
steps:
  - role: test-first
  - check: tests
    on_fail: 1
    max_rounds: 2
  - role: focused-reviewer
  - check: verdict
    on_fail: 1
    max_rounds: 1
triggers: [manual]
```

## Crea los tuyos

Las plantillas son de solo lectura. Copia una y cambia la copia.

```sh
hedy flow new cuidadoso --from focused-review   # un flujo del proyecto; --global para todos
hedy flow edit cuidadoso                         # lo abre en $EDITOR y lo comprueba al guardar
hedy flow import ./cuidadoso.txt                 # un flujo escrito como texto; --replace para sobrescribir
```

`hedy flow edit` solo guarda un flujo que puede correr. Si algo no cuadra, te dice en qué línea y
te ofrece reabrirlo con tus cambios. Un flujo importado o copiado empieza solo a mano.

En la app, la pestaña **Flujos** muestra el mismo flujo como **Lienzo** o como **Lista**:

- **Duplicar para editar** crea tu copia de una plantilla.
- **Agregar paso**, o el **+** de una línea, inserta un paso después del seleccionado. Arrastra
  el punto de un paso hasta otro para conectarlos.
- El panel lateral define el rol del paso, su modelo, su cuenta, a dónde sigue y cuántas vueltas
  puede dar una vuelta atrás.
- Lo que falta resolver aparece mientras editas. **Guardar** y **Ejecutar** siguen apagados
  hasta que no quede nada.

### El flujo por defecto de un proyecto

```sh
hedy flow default essential   # las tareas de «Cambiar código» del proyecto empiezan con este flujo
hedy flow default             # muestra el actual
hedy flow default --clear     # vuelve a una sola IA
```

En la app: **Usar por defecto** en cualquier flujo que pueda correr.

### Al terminar una tarea

Activa **Al terminar una tarea del proyecto** en el panel de un flujo. Cuando una tarea normal del
proyecto termina con cambios, ese flujo la retoma en la misma copia: sus revisores ven los cambios
y su programador puede corregirlos. Solo vale para los flujos del propio proyecto. Antes de enviar
una tarea, el compositor te avisa de que un flujo la retomará.

## La biblioteca de roles

Los roles son las IAs que usa un flujo. Hedy trae estos:

| Rol | Id | Puede |
|---|---|---|
| Arquitecto | `architect` | Solo leer; escribe el plan |
| Programador | `programmer` | Escribir y correr comandos |
| Programador con tests | `test-first` | Escribir los tests del pedido y luego el código |
| Tester | `tester` | Escribir y correr los tests |
| Revisor | `reviewer` | Solo leer; da un veredicto |
| Revisor acotado | `focused-reviewer` | Solo leer; devuelve el trabajo solo por un error concreto |
| Seguridad | `security` | Solo leer; busca problemas de seguridad y privacidad |

```sh
hedy roles                                   # lista
hedy roles show reviewer                     # un rol como texto
hedy roles new revisor-api --from reviewer   # copia uno y lo abre en tu editor
hedy roles edit reviewer                     # tu versión reemplaza la de Hedy en este proyecto
hedy roles remove reviewer                   # vuelve la de Hedy
```

Consulta las referencias de [`hedy flow`](/hedy/es/reference/cli/flow/) y
[`hedy roles`](/hedy/es/reference/cli/roles/) para todas las opciones, incluidas `--model`,
`--permissions`, `--yes` y `--json` para scripts.

## Flujos compartidos con un equipo

En un proyecto enlazado a un [equipo](/hedy/es/guides/sync-and-teams/), los admins pueden compartir
flujos y roles. Aparecen en «Del equipo» y son de solo lectura; duplica uno para cambiarlo.

```sh
hedy flow share cuidadoso           # solo admins; llega a los demás en la próxima sincronización
hedy flow unshare cuidadoso
hedy roles share revisor-api
hedy roles unshare revisor-api
```

Un flujo compartido nunca lleva una cuenta: cada persona lo corre con la suya. Un rol compartido
no puede reemplazar uno de los roles de Hedy.

Un flujo del equipo que corre su propio comando de tests no empieza hasta que permites ese comando
exacto en tu computadora. La app lo pregunta en el diálogo de ejecución («Permito estos comandos
en este PC») y `hedy flow run` lo pregunta en la terminal. Para permitirlo de antemano:

```sh
hedy flow allow "npm test"
```

Si el comando cambia, Hedy vuelve a preguntar.
