---
title: Solución de problemas
description: Problemas frecuentes con hooks de Git, confianza de agentes, stage parcial, monorepos y linters duplicados.
---

## Revisa los hooks de Git antes de instalar

Si recibes un proyecto desconocido, ábrelo en un entorno aislado, sin credenciales ni perfiles personales. Usa una copia confiable de Git y Ariki. Revisa los archivos antes del primer checkout y antes de habilitar tareas del editor o instalar dependencias. Un hook de Git puede ejecutarse antes de que Ariki se inicie.

`ariki doctor --hooks` revisa los comandos de hooks configurados y los archivos ejecutables de eventos conocidos, como `post-checkout` y `pre-commit`, en el directorio de hooks que Git resuelve. Avisa si encuentra carpetas de automatización como `.husky`, `.githooks` o un archivo `.vscode/tasks.json`. Su presencia no demuestra que estén activos.

Ariki repite la revisión estática al iniciar una sesión del agente y, si el control de cierre está activo, antes de él. Una alerta, o una revisión que no puede completarse, pausa las tareas de inicio, incluidas las actualizaciones programadas. Al cierre bloquea la sesión hasta tres veces seguidas y después la deja terminar. Revisa los hooks en un entorno aislado y abre otra sesión tras resolver la alerta. Git y otras herramientas pueden ejecutar hooks por su cuenta.

Ariki también avisa si el repositorio o el directorio de trabajo configura monitores externos, comandos SSH, filtros, programas de comparación, fusión o firma y asistentes de credenciales, salvo que hayas [aprobado esa combinación exacta](#revisar-una-alerta-de-git-lfs) en este directorio de trabajo. Ante una alerta, el control de cierre avisa que no pudo evaluar los cambios. Esos bloqueos se cuentan aparte de los reintentos del propio control de cierre, así que una alerta nunca gasta los reintentos pensados para defectos de código. Reinicia tras la revisión y ejecuta `ariki check` sobre los cambios pendientes.

Las referencias a herramientas de descarga como curl o wget, incluso en comentarios, requieren revisión. También se señalan enlaces, archivos que no se pueden inspeccionar o superan 256 KiB, y registros de Ariki modificados, deshabilitados, duplicados o incompletos. Mientras haya una alerta, `ariki init` se detiene con un error antes de escribir archivos del proyecto o hooks de agentes (`ariki init --no-git-hooks` omite esta revisión) y `ariki doctor --hooks --fix` no repara. `ariki doctor --hooks` termina con un código distinto de cero cuando informa una alerta. Comprueba el contenido con el responsable del proyecto. El análisis es estático y puede pasar por alto comandos indirectos. No certifica la seguridad del proyecto.

Con Git anterior a 2.54, Ariki escribe hooks clásicos solo en el directorio de hooks predeterminado de Git y nunca sobrescribe un archivo o enlace existente. Los directorios enlazados generan una alerta en la revisión previa. Si la ruta configurada apunta a otro directorio normal, `ariki init` se detiene con un error. Esto no es una alerta de la revisión: los archivos de configuración del proyecto que `ariki init` escribe primero se quedan y no se instalan hooks de agentes. Usa Git 2.54 o posterior para conservar otro gestor y registrar los hooks por nombre. Un archivo de hook existente queda sin cambios y no ejecuta la comprobación de Ariki para ese evento. Para añadirla, llama a `ariki git <evento> "$@"` desde ese archivo.

Ariki escribe el comando de cada hook antes que su evento. Si Git se interrumpe entre ambos, el registro queda incompleto y la revisión lo señala. Revísalo con el responsable del repositorio y restaura la configuración local desde una copia de confianza antes de volver a instalar.

## Revisar una alerta de Git LFS

Solo se pueden aprobar los filtros estándar de Git LFS (clean, smudge y filter-process, incluido el modo skip), ssh sin argumentos para core.sshCommand y gpg sin argumentos para gpg.program o gpg.openpgp.program. Los demás valores requieren revisión cada vez. Usa un PATH de confianza y revisa los programas por separado. El guard de shell bloquea solicitudes directas de aprobación del agente cuando el cliente las envía a Ariki. Mantén el directorio de aprobaciones fuera del alcance de escritura del agente. Una terminal interactiva por sí sola no demuestra quién escribe.

1. Ejecuta `ariki doctor --hooks` en un entorno aislado. Si todos los comandos detectados se pueden aprobar y aún no tienen aprobación, verás un ID. Ese ID identifica la configuración y por sí solo no demuestra que sea segura.
2. Revisa en privado los valores locales, los del directorio de trabajo y los archivos incluidos con un editor de confianza. Comprueba también los programas y scripts a los que apuntan. Si tienes dudas, detente y consulta al responsable. No pegues valores sensibles en un chat.
3. Sustituye ID por el identificador actual en `ariki doctor --hooks --approve-commands ID`. Escribe `approve` en la terminal. Repite el diagnóstico y abre una sesión nueva si se resolvieron todas las alertas.
4. Para retirar el permiso ejecuta `ariki doctor --hooks --forget-commands`.

Ariki guarda una huella SHA-256 en una carpeta privada de tu usuario, fuera del proyecto. Cambiar los comandos detectados o usar otro checkout exige otra aprobación. Cada checkout conserva una sola aprobación, así que aprobar una configuración nueva reemplaza la anterior. Si restauras exactamente la última configuración aprobada, vuelve a coincidir hasta que la revoques. Los cambios en los ejecutables externos quedan fuera de la huella. Las alertas por descargas en hooks, registros alterados o enlaces simbólicos en cualquier directorio de la ruta siguen activas.

## Los hooks no corren

Si un hook parece inactivo, ejecuta `ariki doctor --hooks` en el directorio afectado. Por ejemplo, si Ariki muestra `Command safety · pre-tool: registered · not observed`, revisa la definición con `/hooks` en Codex, pídele a Codex que ejecute `git status` en un repositorio de confianza y vuelve a comprobarlo.

Ejecuta `ariki doctor --hooks` para comparar los hooks del usuario y del proyecto en Claude Code y Codex. El informe muestra llamadas recientes incluso cuando falta el archivo del proyecto.

Una coincidencia en ambos perfiles indica un posible solapamiento. Los filtros del cliente determinan si se ejecutan ambos. Las llamadas sin registro directo pueden venir de un script intermediario, una prueba o una configuración anterior. El historial separa entradas inválidas, bloqueos de políticas y fallos de controles tras una edición. Ariki verifica rutas absolutas simples de ejecutables, incluso con argumentos, sin ejecutar los comandos. No puede confirmar si un proceso externo se cayó antes de registrar una llamada.

- **Registered** indica que el evento coincide con el instalador. Si ves `custom settings (review)`, revisa el filtro y el tiempo de espera del evento. `ariki init` conserva esos valores e indica qué eventos tienen ajustes personalizados o duplicados. La prueba de cada adaptador simula una solicitud denegada en memoria sin ejecutarla.
- **Calls** cuenta las ejecuciones completadas por Ariki en este directorio durante siete días. Un rechazo es una respuesta válida. Las entradas inválidas son datos JSON mal formados o que no son objetos. El informe muestra el tiempo desde la última llamada y la duración máxima. Si la telemetría está desactivada o es ilegible, el historial no está disponible. Un proceso que no arrancó o agotó su tiempo antes de registrar el evento puede no dejar rastro. Tras dos entradas inválidas en una hora, la barra de Ariki sugiere `ariki doctor --hooks`.
- **Hooks externos** nunca se ejecutan. Ariki revisa rutas absolutas simples y ciertas comillas en plugins activos de Claude. En la configuración de usuario de Claude y Codex, repite `--retired-hook /ruta/absoluta` por cada script retirado por tu instalador. Consulta los registros del cliente ante fallos de ejecución.
- **Reparación** con `ariki doctor --hooks --fix` después de revisar el informe. Responde `yes` para quitar grupos idénticos de Ariki en el proyecto. La copia contigua `.ariki.bak` conserva el original. Mantenla privada y fuera de Git. Para restaurarla, cópiala sobre el archivo editado. Una copia existente detiene la reparación. La configuración de usuario queda intacta.

Ejecuta `ariki doctor` para revisar la configuración y `git hook list pre-commit` para ver qué ejecutará Git. Los hooks con nombre requieren Git 2.54+; en versiones anteriores Ariki escribe hooks clásicos en el directorio de hooks predeterminado de Git sin sobrescribir los existentes.

## Comparar un inventario de Codex

Si tienes un resultado actual de `hooks/list` de Codex, envía **un solo objeto** de su lista `data` a `ariki doctor --hooks --codex-inventory-stdin`. Elige la entrada de este directorio de trabajo. Mantenla en privado. Ariki lee el inventario sin iniciar Codex, ejecutar hooks ni conceder confianza. Ejecuta `ariki doctor --hooks` por separado para consultar la actividad local.

- Envía un objeto JSON de hasta 256 KiB por una tubería o redirección. Se rechazan la respuesta completa, una lista y la entrada interactiva.
- `cwd` debe coincidir exactamente con la ruta absoluta de la raíz del directorio de trabajo. Incluye las listas vacías `errors` y `warnings` y una lista `hooks`. Cada hook requiere un booleano `enabled` y cadenas no vacías para `key`, `source`, `sourcePath`, `eventName`, `handlerType` y `trustStatus`.
- Obtén un inventario nuevo después de cambiar la configuración. Ariki compara los comandos directos de Ariki en `.codex/hooks.json` del proyecto y `$HOME/.codex/hooks.json` por origen, ruta, evento y posición. Los scripts intermediarios y los perfiles en rutas personalizadas pueden quedar fuera de la comparación.

Un inventario sintético podría producir esta línea.

```text
Configured timeout 10s · Command safety (project 0/1): listed, enabled, command unverified, slot trust: modified
```

El límite de 10 segundos procede del archivo local del hook. Si falta o no es un entero positivo, el informe muestra `unknown`. Este valor no indica cuánto duró el hook ni si agotó su tiempo.

`project 0/1` señala la segunda posición del primer grupo del proyecto. Los índices empiezan en cero y pueden cambiar al recargar. Aquí falta `command`, así que `modified` solo describe esa posición. Revisa la definición con `/hooks` en Codex.

Si el inventario incluye `command`, el texto debe coincidir exactamente con el comando local. Una diferencia o una coincidencia ambigua produce `discovery and trust unknown`. `not listed` indica que falta una entrada para ese origen y evento. El código de salida 0 indica que terminó la comparación, incluso si no se encontraron comandos directos. No demuestra que un hook se ejecutara o aplicara una regla.

Este modo es incompatible con `--fix`, `--retired-hook`, `--approve-commands` y `--forget-commands`.

## Git avisa que no puede acceder a una carpeta temporal

Ejecuta `git status --porcelain` en la misma terminal o sesión del agente. Si Git termina correctamente y no muestra rutas, el aviso por sí solo no debería bloquear la revisión desde Ariki 0.5.2. Comprueba la versión con `ariki --version` y vuelve a ejecutar `ariki guide`.

Si Git falla, revisa el error y los permisos de la sesión para acceder al repositorio y a la carpeta temporal. Repite el comando de Git antes de volver a ejecutar Ariki.

## Falló una revisión — ¿qué hago ahora?

Lee el archivo y la regla reportada, reproduce en local con `ariki check --stage`, corrige el problema, prepara el cambio y reintenta. Si falta una herramienta, consulta `ariki doctor` y `ariki setup`.

## ¿La documentación sigue coincidiendo con el código?

Kimün verifica enlaces muertos y presupuesto de contexto de agentes:

```bash
km docs refs --fail-on-dead
km docs context --max-tokens 12000
```

Activa `stale_docs = true` en `[gate]` para exigir actualizaciones de guías junto al código vinculado y usa `km docs stale` para revisar deuda anterior.

## Solo una parte de un archivo está en stage

La salud del código mide exactamente el contenido en stage, mientras algunos linters leen la copia de trabajo en disco (Ariki lo indica).

## Monorepos con varios lenguajes

Usa `km impact --since-ref origin/main --affected` para listar solo los proyectos afectados por un diff y filtrar tus pruebas.

## Kimün no puntúa uno de mis lenguajes

Ejecuta `km loc` para ver qué lenguajes lee Kimün. Los archivos no cubiertos no fallan los gates de salud; sus linters, escaneo de secretos y pruebas siguen corriendo.

## Mi proyecto ya hace lint en pre-commit

No hace falta configurar nada: al hacer commit Ariki inspecciona `.pre-commit-config.yaml`, lefthook, husky, lint-staged y simple-git-hooks y omite automáticamente herramientas duplicadas. Pon `checks.skip_duplicates = false` si deseas correrlas dos veces.

## Diagnóstico de fallos de hooks

Usa `ariki doctor --hooks` para buscar registros con el mismo evento, comando y filtro en los perfiles de usuario y proyecto de Claude Code y Codex. La primera coincidencia muestra el grupo y la posición del comando, ambos desde cero. Revisa los dos registros en el cliente. Una coincidencia no demuestra que se ejecuten dos veces. Ariki no interpreta el contenido de scripts personalizados.

Si ya tienes datos de Codex, puedes revisar un fallo sin repetir la acción. Envía a `ariki doctor --hooks --codex-events-stdin` un objeto JSON de hasta 256 KiB. Usa como `inventory` una entrada de `hooks/list` para el directorio actual y como `events` entre 1 y 256 notificaciones `hook/completed` de la misma configuración. Mantén los datos en memoria local. No pegues registros reales en incidencias.

Ejemplo sintético en la raíz de un repositorio. El código 5 corresponde al fallo informado. Sin inventario de comandos, la posición queda como `unknown`.

```sh
python3 - <<'PYTHON' | ariki doctor --hooks --codex-events-stdin
import json
from pathlib import Path

inventory = dict(cwd=str(Path.cwd()), hooks=[], warnings=[], errors=[])
error = dict(kind="error", text="hook exited with code 5")
run = dict(eventName="preToolUse", source="user", displayOrder=2,
           status="failed", durationMs=4, entries=[error])
event = dict(method="hook/completed", params=dict(run=run))
print(json.dumps(dict(inventory=inventory, events=[event])))
PYTHON
```

El informe separa estado, duración y código de salida. Solo atribuye una posición tentativa a una coincidencia única, habilitada y de confianza en el inventario. Un bloqueo puede ser intencional. Revisa los fallos en `/hooks`. El código de salida cero del diagnóstico indica que generó el informe. No confirma que el cliente haya aplicado las decisiones.

La comparación cubre eventos comunes. Puede omitir comandos equivalentes escritos de forma distinta. En modo por lotes, si falta `sourcePath`, `handlerType` o `displayOrder` en el evento, la posición queda sin determinar.

## Observar hooks síncronos de Codex

Con un cliente de Codex App Server, activa `ariki doctor --hooks --codex-stream-stdin` para recibir diagnósticos durante una sesión. El cliente debe enviar los eventos. Ariki no se conecta a una terminal existente ni recupera el historial.

### Integración opcional con Node.js

Copia y revisa los tres módulos de [ejemplos de Ariki](https://github.com/ariki-tools/ariki/tree/v0.14.0/examples) en tu cliente. El ejemplo busca Git en `/usr/bin` y `/bin`. Si Git solo está instalado en otra ubicación, adapta la ruta fija con un directorio de confianza del sistema. Usa rutas absolutas de confianza para el ejecutable de Ariki y la raíz Git local. Nunca aceptes el ejecutable desde la configuración del repositorio. Pasa el ID del hilo y una función `request(method, params)` que devuelva el resultado RPC de la misma conexión. El cliente debe emitir cada notificación completa como `notification` y la desconexión como `close` en un EventEmitter de Node.js.

Inicia la observación antes del turno. El cliente mantiene el control de los permisos. Estas funciones de interfaz y de ejecución las proporciona tu aplicación.

```js
import {observeHooks} from "./codex-observer.mjs";

const observer = await observeHooks({binary, cwd, threadId, request, events})
  .catch(() => null);
try {
  await runTurn();
} finally {
  const result = await observer?.close();
  if (result?.complete) showLocalReport(result.report);
  else showUnavailable();
}
```

El informe se entrega al cerrar. Si se pierde la conexión, faltan pares o falla el lector, muestra un diagnóstico no disponible. Una captura completa no demuestra que se haya aplicado una regla. Reinicia la observación si cambia la configuración. La espera del inventario y la del cierre tienen límites separados de cinco segundos. Si el inicio del observador lanza una excepción, el ejemplo oculta la ruta del ejecutable e indica que el diagnóstico no está disponible.

### Integración manual

Crea una tubería local exclusiva. Envía como primera línea la entrada de `hooks/list` del proyecto y después las notificaciones síncronas `hook/started` y `hook/completed` de un solo hilo, un objeto JSON por línea. Usa el [filtro de ejemplo](https://github.com/ariki-tools/ariki/blob/v0.14.0/examples/codex-hook-feed.mjs) en el cliente. Pasa a `hookFeed` la entrada estándar del proceso de diagnóstico, el inventario y el ID del hilo. Registra `observe` en el cliente antes del turno, retíralo y llama a `close()` al terminar. Reinicia la captura si cambia la configuración. Evita enviar conversaciones, guardar el flujo o conectar la salida completa de Codex.

Para comparar posiciones en vivo se requieren `sourcePath`, `handlerType` y `displayOrder` en ambas notificaciones. Si falta alguno, la captura termina con error. Usa el modo por lotes para posiciones incompletas. Consulta `active()` al iniciar y después de cada envío. El ejemplo se detiene ante un error de conexión, una línea demasiado grande o más de 1 MiB en cola. Revisa el código de salida del proceso de diagnóstico para detectar entradas rechazadas.

Cada línea admite 256 KiB incluido el salto de línea. El máximo es de 256 ejecuciones. Cada par válido se muestra en cuanto termina. Un cierre incompleto, dos inicios simultáneos con el mismo ID o un cambio de hilo producen un error. Los resultados anteriores solo representan esos pares. Una posición es una pista para revisar en `/hooks`.

Prueba sintética desde el código fuente de Ariki

```sh
cargo build
node tests/codex-hook-feed.mjs | target/debug/ariki doctor --hooks --codex-stream-stdin
```
