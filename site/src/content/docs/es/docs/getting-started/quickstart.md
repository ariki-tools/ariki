---
title: Inicio rápido
description: Ejecuta tu primera revisión manual con Ariki en menos de dos minutos, sin cuenta de IA ni cambios en hooks.
---

Empieza con Git en un proyecto de confianza. Puedes revisar un cambio sin cuenta de IA. Los comandos del proyecto pueden ejecutar código en tu equipo, así que revisa primero repositorios desconocidos.

## 1. Instala Ariki

```bash
brew install ariki-tools/tap/ariki     # macOS y Linux; incluye git y kimün
```

¿Prefieres otro método? Consulta [Instalación y herramientas](/es/docs/getting-started/install/).

## 2. Inspecciona tu repositorio

Ejecuta `ariki doctor` y `ariki guide` en la carpeta del proyecto. `ariki guide` mira el estado de Git y sugiere un siguiente paso sin correr pruebas ni instalar nada.

```bash
ariki doctor
ariki guide
```

## 3. Revisa un cambio sin guardar

Haz una edición pequeña en una rama (por ejemplo, cambiar el texto de un botón) y revísala:

```bash
git diff
ariki check
```

Lee el primer aviso. Si una función acumula demasiadas ramas, extrae una decisión a una función con nombre claro, repite `ariki check` y verifica el comportamiento con una prueba.

## 4. Revisa lo que preparas para commit

Selecciona archivos con `git add` y revisa únicamente el stage:

```bash
git diff --cached
ariki check --stage
```

Cuando quieras automatizar los controles en cada edición, commit y push, continúa con [Activar hooks](/es/docs/getting-started/enable-hooks/).
