---
title: Configuración
description: Configura umbrales, linters, escáneres SAST, reglas de guard y revisores en .ariki.toml.
---

`.ariki.toml` guarda solo lo que sobrescribes; cada clave y valor por defecto está en [`templates/ariki.toml`](https://github.com/ariki-tools/ariki/blob/main/templates/ariki.toml). Las claves desconocidas producen error para que una errata nunca desactive un gate en silencio.

## Ejemplo de `.ariki.toml`

```toml
[gate]
fail_below = "A-"            # nota mínima del proyecto en push
cognitive_max = 12           # más estricto que el valor por defecto 15
stale_docs = true            # avisar si cambia código sin actualizar guías vinculadas
push_scope = "changed"       # o "project" para comparar el puntaje global

[commit]
agent_attribution = "omit"
signoff = true               # exigir Developer Certificate of Origin (git commit -s)

[checks]
lint = "cargo clippy --all-targets -- -D warnings"
test = "cargo test --quiet"
# required_sast = "opengrep" # o "semgrep" con archivo de reglas en la raíz

[guard]
extra_deny = ["terraform\\s+destroy", "kubectl\\s+delete\\s+ns"]

[review]
agents = ["claude", "codex"]
models.codex = { deep = "gpt-6" }
```

## Configurar el comando de tests

Define `test` en `[checks]` con el comando que ejecuta tus tests antes de un push y en `ariki ci`. Si está vacío y el repositorio tiene código, el control de push informa `no tests ran` y `ariki doctor` muestra una advertencia. Ambos sugieren un comando si lo detectan. Revísalo antes de configurarlo, porque Ariki lo ejecutará.

Un comando que solo contiene espacios en blanco cuenta como vacío. En `ariki ci --json`, busca `lint` o `test` en `skipped` con el motivo `not_configured`. El aviso de tests ausentes también cubre los scripts `.sh` y `.bash` versionados. Una entrada en blanco en `[ci] steps` hace fallar la ejecución aunque una versión anterior haya guardado un resultado exitoso. Por ejemplo, `ci.steps[0]` indica la primera entrada. Configura su comando o elimina esa entrada.

El aviso no bloquea el push y solo considera esta opción. No cuenta los tests que se ejecutan en la CI remota o en otro gestor de hooks.

## Exigir un escáner SAST

Agrega `required_sast = "opengrep"` o `required_sast = "semgrep"` en `[checks]` y versiona `.opengrep.yml` o `.semgrep.yml` en la raíz del repositorio. Con un escáner obligatorio, `ariki push-check`, el hook `pre-push` y `ariki ci` analizan desde un checkout limpio y bloquean si falta la herramienta, las reglas o hay hallazgos.

## Lint progresivo para Ruby

Activa `progressive_lint = ["rubocop"]` en `[gate]` para corregir código Ruby sin tener que resolver todos los avisos anteriores del archivo. Ariki bloquea las infracciones nuevas y las métricas que empeoran. El valor predeterminado es `[]`.

Por ejemplo, si reduces la complejidad de un método de 15 a 12 y el límite es 10, Ariki reconoce la mejora. Subir a 16 o introducir otro método con complejidad 12 sigue bloqueando el cambio. Corregir una infracción no permite añadir otra distinta.

Instala RuboCop y Ruby con Prism solo al activar este control. El análisis compara la clase, el módulo y el método de cada aviso. Una infracción idéntica en otro método cuenta como nueva. Si RuboCop excluye un archivo solicitado o no se puede verificar su origen, el control se detiene. Las declaraciones repetidas se distinguen por orden. Los bloques dinámicos de un método pueden compartir identidad. Con los linters activos, Ariki compara archivos `.rb` con las mismas reglas actuales. Al editar y terminar una sesión compara el archivo local con HEAD. `ariki check --stage` compara el contenido preparado en Git con HEAD. El push y `ariki ci` comparan HEAD con el ancestro común de HEAD y la base indicada. Los comandos de lint del proyecto siguen ejecutándose completos.

Cada aviso heredado solo se puede usar una vez. Deben coincidir la ruta, la regla, la gravedad, la columna, el texto de la línea y el mensaje. Ariki reconoce mejoras de métricas numéricas, listas de parámetros más cortas en métodos con encabezado único y desplazamientos de referencias en avisos de alineación y métodos duplicados. Los archivos nuevos o renombrados empiezan sin historial. Los errores de sintaxis, la ausencia de RuboCop y los informes inválidos bloquean el control.

Ariki ejecuta hasta cuatro procesos de RuboCop en paralelo. El tiempo disponible es de 40 segundos al editar, 120 segundos al finalizar la sesión o hacer commit y 600 segundos para push y CI. Si no termina, el control falla.

## Calidad progresiva del proyecto

Si el proyecto tiene una C y el objetivo es B, puedes aceptar una mejora de 72 a 74 sin bajar el objetivo. Una caída a 71 bloquea el cambio. Activa solo las comparaciones que necesites.

```toml
[gate]
fail_below = "B"
progressive_score = true
cognitive_max = 15
progressive_complexity = true
progressive_maintainability_min = 65
```

Para los controles progresivos de duplicación, complejidad y mantenibilidad, un clon parcial necesita Git 2.45 o posterior. Con una versión anterior usa un clon completo. Ariki compara los archivos de los commits sin descargar objetos ausentes.

- **Nota del proyecto.** Si la base ya cumple el mínimo, el cambio debe mantenerlo. Por debajo de la meta, ni la nota ni el puntaje sin redondear pueden bajar. Siguen vigentes los controles de tendencia de Kimün y los límites independientes del proyecto.
- **Complejidad cognitiva.** Se compara cada función por ruta y nombre. Si supera el límite, puede conservar o reducir su complejidad. Cuando cambia la lista de valores de funciones homónimas y queda alguna por encima del límite, se exige revisión.
- **Mantenibilidad.** El mínimo opcional (0 a 100) se aplica al índice de Kimün (`km miv`) de cada archivo. Un archivo por debajo del mínimo puede mantener o mejorar su índice. Las rutas nuevas, incluidos los archivos renombrados, no heredan excepciones.

Cada control de complejidad o mantenibilidad exige una nueva medición para cada archivo que midió en la base y que aún existe. Los archivos eliminados quedan fuera. Si Git detecta un cambio de nombre, la ruta nueva debe tener una medición y cumplir la meta completa. Si falta una medición, revisa las exclusiones, los tipos de archivo y los archivos vacíos. Git usa un 50 % de similitud y limita la búsqueda exhaustiva de renombres a 1.000 candidatos. Una reescritura grande puede aparecer como una eliminación y una adición. Revisa por separado las exclusiones de rutas nuevas. La nota global por sí sola solo detecta la pérdida total de código medible.

Los tres controles son opcionales, independientes de la duplicación y están desactivados por defecto. Para push y CI, usa un árbol limpio y ejecuta `ariki ci --strict --base origin/main`. Sustituye `origin/main` por el destino real de la rama. Ariki necesita Kimün y un único ancestro común. No reutiliza resultados de CI. Una referencia al propio HEAD no sirve para justificar deuda previa. La complejidad y la mantenibilidad se miden sobre archivos versionados de ambos commits. Antes de activar una opción, actualiza los clientes a 0.12.0 o superior.

Si ninguna revisión contiene código, Ariki muestra un aviso. Si solo la nueva revisión pierde todo el código medible, el control de nota bloquea el cambio. Revisa las exclusiones antes de reintentar. El primer código medible debe cumplir la meta. El resumen de texto de CI incluye las notas y los objetivos. El JSON de CI conserva su formato sin diagnósticos. Si Git elige HEAD como base de un push de etiquetas o de eliminación de ramas, se exigen las metas completas, aunque no se agregue código.

## Duplicación progresiva

Activa `progressive_duplication = true` en `[gate]` para impedir que crezca la duplicación heredada y bloquear líneas añadidas en bloques duplicados durante el push y en `ariki ci`.

Si el bloque abarca las líneas 40 a 52 y añadiste las líneas 38 a 42 y 49 a 50, Ariki señala primero las líneas 40 a 42. Ejecuta `km dups --show-all --format json` en la misma copia de trabajo y revisa todas las ubicaciones del grupo. El aviso indica dónde coincide tu cambio con el bloque. La duplicación podía existir antes. El bloqueo se mantiene.

Kimün aplica las reglas de `.gitignore` versionadas en cada revisión. Ariki crea un directorio `.git` vacío en la copia temporal, sin copiar hooks ni ajustes locales de Git. Revisa por separado los cambios en las reglas de exclusión porque pueden cambiar qué archivos se cuentan.

Usa la rama destino real de la solicitud de cambio. Por ejemplo, si la rama depende de otra, ejecuta `ariki ci --fresh --base origin/parent`. Se necesita un único ancestro común y suficiente historial. La comparación progresiva vuelve a medir ambas revisiones. Guarda las líneas de resumen del trabajo de CI para seguir la evolución. Un aumento de líneas duplicadas falla incluso cuando baja el porcentaje. Las líneas nuevas dentro de duplicados también fallan aunque se elimine otra copia.

Usa un clon completo y Kimün con conteos de líneas (probado con 0.54.0). Si el árbol está limpio, Ariki compara archivos normales de ambas revisiones en directorios temporales y verifica los conteos locales. El push con cambios locales sigue incluyendo esos archivos. Reserva espacio para ese árbol. La comparación no sigue enlaces simbólicos ni entra en submódulos. Revisa los cambios en exclusiones, archivos generados y configuración de Kimün por separado. Los controles de seguridad conservan la referencia solicitada. La plantilla de CI con límite fijo mantiene su control independiente.

El límite predeterminado sigue en 5 %. Por encima del `max_dup_ratio` de `[gate]`, el porcentaje debe mantenerse o bajar frente a una base distinta de HEAD. Incluso por debajo del límite, Ariki bloquea líneas añadidas dentro de duplicados, incluidos cambios en bloques existentes y archivos renombrados. Ariki identifica las líneas añadidas desde el ancestro común de HEAD y la base. En el push incluye cambios locales del directorio de trabajo. Usa `ariki ci --base origin/main` con una base disponible y confiable. Actualiza todos los clientes antes de activar esta opción. Una medición incompleta bloquea la operación.

Con esta opción activa, también se aplican los límites de duplicación de `.kimun.toml`, incluido su `max_dup_ratio` de `[dups]`. Sin ella, el push pasa `--max-dup-ratio` con el valor de `.ariki.toml`, que tiene prioridad sobre ese porcentaje. `ariki init` puede crear `.kimun.toml` con `km init`, así que revisa ese límite antes de activar la opción. Si Kimün rechaza la medición, ejecuta `km dups --show-all --format json` para revisar el motivo. Por ejemplo, una deuda estable del 8 % puede pasar el control progresivo de Ariki y superar un límite independiente del 2 % de Kimün.

El workflow de GitHub que escribe `ariki init --ci` no lee esta opción. Ejecuta `km dups --max-dup-ratio 5.0`, falla con deuda superior al 5 % y no bloquea líneas añadidas. Cambia ese paso antes de activar la opción.

## Limpiar worktrees

`worktree.regenerable` contiene los nombres de archivos y carpetas que `ariki wt clean` puede borrar junto con un worktree integrado, porque una herramienta los vuelve a crear. Tu lista reemplaza la predeterminada. Usa `worktree.also_regenerable` para agregar nombres, o rutas desde la raíz como `"api/bin"`. Cualquier otro archivo ignorado que no exista en otro lugar conserva el worktree. Consulta [qué conserva clean](/es/docs/guides/worktrees/#qué-conserva-clean). Las versiones de Ariki anteriores a 0.29.0 rechazan ambas claves, así que actualiza todas las instalaciones antes de incluirlas en el repositorio.

## Firmas de IA

Por defecto, `ariki init` pide omitir créditos automáticos de IA en commits y descripciones de PR o MR. Conserva las firmas y los créditos humanos.

Configura `agent_attribution` en la sección `[commit]` de `.ariki.toml`. Vuelve a ejecutar `ariki init` con los mismos agentes y revisa el diff. Si tienes otro gestor de hooks de Git, usa `--no-git-hooks`.

- `"omit"` es el valor predeterminado. Para Claude Code, Ariki añade cadenas vacías en `attribution.commit` y `attribution.pr` en `.claude/settings.json` si faltan. También configura `attribution.sessionUrl` en `false` si falta para omitir el enlace de sesión. Los ajustes del proyecto tienen prioridad sobre los personales. Ariki conserva el texto personalizado del proyecto y deja intacta la atribución si existe la clave anterior `includeCoAuthoredBy`. Para Codex, Cursor o Antigravity añade una instrucción identificada en `AGENTS.md`. La leen también otros agentes que comparten ese archivo. Si `AGENTS.md` es un enlace simbólico, Ariki avisa y deja intactos el enlace y su destino. Si solo existe `CLAUDE.md`, Ariki espera a que crees la guía compartida. Si editas o mueves la sección, la deja intacta para que la revises.
- `"preserve"` deja la configuración de atribución tal como está. Elige este modo antes de instalar si prefieres administrarla por tu cuenta.
- `"client"` elimina la instrucción exacta de Ariki y los campos vacíos de Claude Code y el valor `false` de `attribution.sessionUrl`, aunque se hayan configurado a mano. El cliente decide qué añadir según sus demás ajustes.

Una instrucción no puede impedir que el cliente o una política de la organización inserte créditos. Ariki no modifica perfiles personales, mensajes existentes ni el historial de Git. Actualiza todos los lectores a 0.16.0 antes de incluir esta clave en el repositorio.
