---
title: Memoria y habilidades
description: Notas y habilidades que tus IAs proponen y tú apruebas, cómo preguntarle a tu memoria y las plantillas de pedidos.
---

Hedy guarda una memoria por proyecto: notas cortas sobre cómo funciona el proyecto y
habilidades, procedimientos paso a paso que tus IAs pueden seguir. Tus IAs leen lo que aprobaste
al empezar cada tarea. Solo pueden proponer notas o habilidades nuevas. Nada se usa hasta que lo
apruebas.

![Memoria: las notas de un proyecto, con dos que se contradicen](../../../../assets/es/memory.png)

## Notas

Una nota es un hecho o una regla, como «Los precios se guardan en USD». Cada nota tiene un tipo:

| Tipo | Qué es | Ejemplo |
|---|---|---|
| Decisión | Algo que elegimos | «Usamos PostgreSQL, no MySQL.» |
| Convención | Cómo lo escribimos | «Los tests van junto al archivo, como `*.test.ts`.» |
| Regla | Obligatorio | «Nunca edites los archivos generados de `gen/`.» |
| Preferencia | Un gusto tuyo | «Funciones cortas.» |

Una nota es de un proyecto o de todos tus proyectos (global). Un proyecto protegido guarda sus
notas para sí y no lee tus notas globales.

### Escribe una nota tú

Las notas que escribes quedan aprobadas en el acto. Tus IAs las leen desde la próxima tarea.

```sh
hedy memory add "Los precios se guardan en USD"
hedy memory add --kind rule "Nunca edites los archivos generados de gen/"
hedy memory add --global --kind preference "Responde en español"
```

Dentro de un proyecto, la nota va a ese proyecto; `--global` la aplica a todos. En la app, abre
**Memoria** y elige **+ Nueva nota**.

Una sesión de IA no puede ejecutar `hedy memory add`: solo tú escribes notas aprobadas.

### Aprueba lo que proponen tus IAs

Mientras trabajan, tus IAs proponen notas que creen que vale la pena guardar. Las propuestas
esperan en **Memoria → Por aprobar** en la app, o en la terminal:

```sh
hedy memory              # notas aprobadas y propuestas, con su número
hedy memory approve 12   # aprueba la propuesta 12
hedy memory reject 13    # borra la propuesta 13; nada más cambia
```

Si una propuesta cambia una nota con el mismo tema, aprobarla reemplaza esa nota. Antes, la app
muestra las dos versiones lado a lado. Si una propuesta solo se parece a una nota, eliges:
**Reemplazar esa**, **Conservar las dos** o **Descartar la propuesta**.

### Contradicciones y notas viejas

Hedy te señala las notas que se contradicen («Estas dos notas se contradicen»). Quédate con la
primera, con la segunda, o marca que **Las dos son válidas**.

Las notas que ninguna tarea usó en más de 60 días pasan a **Para revisar**, para que confirmes
que siguen siendo ciertas.

### Las reglas también revisan tus cambios

Las notas de tipo regla son contra las que `hedy review` compara un cambio. Consulta
[Tareas](/hedy/es/guides/tasks/) y la [referencia de `hedy review`](/hedy/es/reference/cli/review/).

## Pregunta a tu memoria

Haz una pregunta y recibe una respuesta escrita solo a partir de tus notas. Cada afirmación cita
las notas de donde sale.

```sh
hedy memory ask "¿En qué moneda guardamos los precios?"
```

Después de la respuesta aparece cada nota citada, con dónde vive, quién la escribió y cuándo. Si
ninguna nota responde, Hedy lo dice en vez de adivinar, y si ninguna coincide no gasta tokens.

- Dentro de un proyecto, lee lo mismo que leen sus IAs: sus notas, tus notas globales y las de su
  equipo.
- `--all` lee toda tu memoria (lo predeterminado fuera de un proyecto). `--team <nombre>` lee solo
  las notas de ese equipo.
- `--code` busca en el código del proyecto cuando nada escrito responde, nombra los archivos y
  propone la nota que lo habría respondido. La propuesta espera tu aprobación.
- `--json` imprime la respuesta y sus fuentes para scripts.

En la app, usa el buscador de arriba en **Memoria**, o **Pregunta a tu memoria**. Si nada
responde, **Buscar en el código** hace lo mismo que `--code` y **Anotarlo** agrega la nota. Junto
a la respuesta, un grafo muestra tus notas agrupadas por proyecto, equipo y tema, y resalta las
que citó.

Todas las opciones están en la [referencia de `hedy memory`](/hedy/es/reference/cli/memory/).

## Habilidades

Una habilidad es un procedimiento: cuándo usarla y los pasos. Por ejemplo, «correr los tests de
punta a punta»: compilar, levantar el servidor y correr la suite. Cuando una IA termina una tarea
y descubrió un procedimiento reutilizable, lo propone como habilidad. Tú la apruebas o la
rechazas, como una nota.

```sh
hedy skills                          # habilidades aprobadas y propuestas
hedy skills show correr-tests-e2e    # la habilidad completa y sus cambios propuestos
hedy skills approve 4
hedy skills reject 5
hedy skills remove correr-tests-e2e
```

Las habilidades aprobadas se quedan dentro de Hedy. Claude Code las recibe solo en las sesiones
que abre Hedy, como el complemento `hedy` (`/hedy:<nombre>`). Codex, Gemini CLI, Kimi Code y
Antigravity las leen en `.agents/skills` dentro de la carpeta de cada tarea, excluida de git.
Cualquier IA que lea la memoria también las encuentra con las herramientas de Hedy. Tu proyecto y
tus CLIs de siempre no las ven.

En la app, las habilidades están en **Memoria → Habilidades**, con **+ Nueva habilidad** para
escribir una tú.

### Importa y exporta habilidades

```sh
hedy skills import ~/.claude/skills          # un SKILL.md, la carpeta de una habilidad o una carpeta de habilidades
hedy skills import ./skills --global --replace
hedy skills export --to ./exportadas         # escribe <carpeta>/<nombre>/SKILL.md
```

`import` primero muestra qué entra, qué no y por qué. Agrega `--review` para que la IA revise
cada una contra tus notas, o `--no-review` para saltarte esa revisión y no gastar tokens.
`export` nunca reemplaza un archivo que ya existe.

### Comprueba que una habilidad ayuda

```sh
hedy skills check correr-tests-e2e
hedy skills try correr-tests-e2e --task "Agrega un test para la página de pago" --check "npm test"
```

- `check` te dice si una habilidad ayuda o estorba: lo que Hedy mide de ella y lo que la IA ve
  frente a tus notas. Con `--no-review` se queda en lo que mide Hedy, sin tokens.
- `try` corre tareas reales dos veces, con y sin la habilidad, cada una en su copia, y las
  compara. Gasta tokens. Sin `--task`, la IA propone hasta tres; sin `--check`, usa los tests del
  proyecto. `--yes` solo funciona con `--task` y `--check` a la vez.

Consulta la [referencia de `hedy skills`](/hedy/es/reference/cli/skills/).

## Plantillas

Una plantilla es un pedido que repites. Escribe `{nombre}` donde quieras completar algo al usarla.

```sh
hedy template add escribir-tests --text "Escribe tests para {archivo}. Cubre los casos límite."
hedy template add notas-version --project --text "Redacta las notas de la versión desde {tag}"
hedy template list
hedy template remove escribir-tests
```

Las plantillas son globales salvo que pases `--project`. En el chat de la app, escribe `/` al
empezar un mensaje para elegir una. Consulta la
[referencia de `hedy template`](/hedy/es/reference/cli/template/).

## En otras computadoras y con otras personas

Tus notas, habilidades y plantillas pueden seguirte a tus otras computadoras, y un equipo puede
compartir notas que leen las IAs de todos. Consulta [Sincronización y equipos](/hedy/es/guides/sync-and-teams/).
