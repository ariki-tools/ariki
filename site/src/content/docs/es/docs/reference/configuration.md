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

## Exigir un escáner SAST

Agrega `required_sast = "opengrep"` o `required_sast = "semgrep"` en `[checks]` y versiona `.opengrep.yml` o `.semgrep.yml` en la raíz del repositorio. Con un escáner obligatorio, `ariki push-check`, el hook `pre-push` y `ariki ci` analizan desde un checkout limpio y bloquean si falta la herramienta, las reglas o hay hallazgos.

## Lint progresivo para Ruby

Activa `progressive_lint = ["rubocop"]` en `[gate]` para corregir código Ruby sin tener que resolver todos los avisos anteriores del archivo. Ariki bloquea las infracciones nuevas y las métricas que empeoran. El valor predeterminado es `[]`.

Por ejemplo, si reduces la complejidad de un método de 15 a 12 y el límite es 10, Ariki reconoce la mejora. Subir a 16 o introducir otro método con complejidad 12 sigue bloqueando el cambio. Corregir una infracción no permite añadir otra distinta.

Instala RuboCop y Ruby con Prism solo al activar este control. El análisis compara la clase, el módulo y el método de cada aviso. Una infracción idéntica en otro método cuenta como nueva. Si RuboCop excluye un archivo solicitado o no se puede verificar su origen, el control se detiene. Las declaraciones repetidas se distinguen por orden. Los bloques dinámicos de un método pueden compartir identidad. Con los linters activos, Ariki compara archivos `.rb` con las mismas reglas actuales. Al editar y terminar una sesión compara el archivo local con HEAD. `ariki check --stage` compara el contenido preparado en Git con HEAD. El push y `ariki ci` comparan HEAD con el ancestro común de HEAD y la base indicada. Los comandos de lint del proyecto siguen ejecutándose completos.

Cada aviso heredado solo se puede usar una vez. Deben coincidir la ruta, la regla, la gravedad, la columna, el texto de la línea y el mensaje. Ariki reconoce mejoras de métricas numéricas, listas de parámetros más cortas en métodos con encabezado único y desplazamientos de referencias en avisos de alineación y métodos duplicados. Los archivos nuevos o renombrados empiezan sin historial. Los errores de sintaxis, la ausencia de RuboCop y los informes inválidos bloquean el control.

Ariki ejecuta hasta cuatro procesos de RuboCop en paralelo. El tiempo disponible es de 40 segundos al editar, 120 segundos al finalizar la sesión o hacer commit y 600 segundos para push y CI. Si no termina, el control falla.

## Duplicación progresiva

Activa `progressive_duplication = true` en `[gate]` para impedir que crezca la duplicación heredada y bloquear líneas añadidas en bloques duplicados durante el push y en `ariki ci`.

Kimün aplica las reglas de `.gitignore` versionadas en cada revisión. Ariki crea un directorio `.git` vacío en la copia temporal, sin copiar hooks ni ajustes locales de Git. Revisa por separado los cambios en las reglas de exclusión porque pueden cambiar qué archivos se cuentan.

Usa la rama destino real de la solicitud de cambio. Por ejemplo, si la rama depende de otra, ejecuta `ariki ci --fresh --base origin/parent`. Se necesita un único ancestro común y suficiente historial. La comparación progresiva vuelve a medir ambas revisiones. Guarda las líneas de resumen del trabajo de CI para seguir la evolución. Un aumento de líneas duplicadas falla incluso cuando baja el porcentaje. Las líneas nuevas dentro de duplicados también fallan aunque se elimine otra copia.

Usa un clon completo y Kimün con conteos de líneas (probado con 0.54.0). Si el árbol está limpio, Ariki compara archivos normales de ambas revisiones en directorios temporales y verifica los conteos locales. El push con cambios locales sigue incluyendo esos archivos. Reserva espacio para ese árbol. La comparación no sigue enlaces simbólicos ni entra en submódulos. Revisa los cambios en exclusiones, archivos generados y configuración de Kimün por separado. Los controles de seguridad conservan la referencia solicitada. La plantilla de CI con límite fijo mantiene su control independiente.

El límite predeterminado sigue en 5 %. Por encima del `max_dup_ratio` de `[gate]`, el porcentaje debe mantenerse o bajar frente a una base distinta de HEAD. Incluso por debajo del límite, Ariki bloquea líneas añadidas dentro de duplicados, incluidos cambios en bloques existentes y archivos renombrados. Ariki identifica las líneas añadidas desde el ancestro común de HEAD y la base. En el push incluye cambios locales del directorio de trabajo. Usa `ariki ci --base origin/main` con una base disponible y confiable. Actualiza todos los clientes antes de activar esta opción. Una medición incompleta bloquea la operación.

Con esta opción activa, también se aplican los límites de duplicación de `.kimun.toml`, incluido su `max_dup_ratio` de `[dups]`. Sin ella, el push pasa `--max-dup-ratio` con el valor de `.ariki.toml`, que tiene prioridad sobre ese porcentaje. `ariki init` puede crear `.kimun.toml` con `km init`, así que revisa ese límite antes de activar la opción. Si Kimün rechaza la medición, ejecuta `km dups --show-all --format json` para revisar el motivo. Por ejemplo, una deuda estable del 8 % puede pasar el control progresivo de Ariki y superar un límite independiente del 2 % de Kimün.

El workflow de GitHub que escribe `ariki init --ci` no lee esta opción. Ejecuta `km dups --max-dup-ratio 5.0`, falla con deuda superior al 5 % y no bloquea líneas añadidas. Cambia ese paso antes de activar la opción.
