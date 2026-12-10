# Contribuir a CAPRI

[English](../../CONTRIBUTING.md) | Español

Gracias por tu interés en CAPRI. CAPRI es un sistema de inteligencia artificial
de código abierto, Linux-first y local-first, desarrollado en Rust, y se
encuentra actualmente en una etapa inicial de desarrollo. Las contribuciones
deben ayudar a que el proyecto evolucione cuidadosamente sin exagerar lo que ya
está implementado.

## Antes de comenzar

Revisa los [issues existentes](https://github.com/KevinDanielDev/capri/issues)
antes de comenzar el trabajo. Selecciona un issue cuyo objetivo, alcance y
criterios de aceptación correspondan al cambio propuesto. Si el issue no cubre
el cambio, discútelo con el mantenedor en el issue o en una GitHub Discussion
apropiada antes de implementarlo. Espera a que se confirme el alcance cuando el
cambio pueda afectar la dirección del proyecto, la arquitectura, la seguridad o
la política del repositorio.

Aborda un solo issue a la vez. Las funcionalidades del producto y las
decisiones arquitectónicas requieren la orientación del mantenedor; no amplíes
un issue de infraestructura o documentación para incluir trabajo del producto.

## Fork y clonación

Crea un fork del repositorio en GitHub, clónalo y configura el repositorio
original como `upstream`:

```bash
git clone https://github.com/YOUR_GITHUB_USERNAME/capri.git
cd capri
git remote add upstream https://github.com/KevinDanielDev/capri.git
git remote -v
```

Sustituye `YOUR_GITHUB_USERNAME` por tu nombre de usuario de GitHub. El remoto
`origin` debe apuntar a tu fork y `upstream` debe apuntar al repositorio de
CAPRI.

## Preparar la rama de desarrollo

El desarrollo normal se basa en `develop`, no en `main`. Desde un clon nuevo,
crea una rama local que siga a `upstream/develop`:

```bash
git fetch upstream
git switch --create develop --track upstream/develop
```

Antes de comenzar el trabajo en un clon local existente, sincronízalo sin
reescribir el historial compartido:

```bash
git fetch upstream
git switch develop
git pull --ff-only upstream develop
```

## Crear una rama de trabajo

Crea una rama temporal desde la rama `develop` actualizada. Utiliza un nombre
en inglés y uno de los prefijos admitidos por el repositorio:

- `feature/` para una capacidad nueva orientada al usuario o al mantenedor.
- `bugfix/` para corregir un defecto que no sea de una release.
- `docs/` para trabajo exclusivamente documental.
- `refactor/` para reestructuración interna sin cambio intencional de
  comportamiento.
- `chore/` para trabajo de mantenimiento o del repositorio.
- `ci/` para integración continua o automatización.

Por ejemplo:

```bash
git switch --create docs/issue-11-contribution-guidelines
```

Mantén la rama limitada al issue seleccionado. No fuerces pushes ni reescribas
el historial compartido.

## Realizar y validar el cambio

Instala las herramientas documentales versionadas sin ejecutar scripts de ciclo
de vida:

```bash
npm ci --ignore-scripts
```

Ejecuta las validaciones del repositorio antes de solicitar la revisión:

```bash
npm run validate
git diff --check
```

Para cambios de Rust, ejecuta también las validaciones correspondientes del
workspace con bloqueo de dependencias:

```bash
cargo check --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Si la auditoría de dependencias es relevante para el cambio, instala la
herramienta fijada y ejecútala:

```bash
cargo install cargo-audit --version 0.23.0 --locked
cargo audit
```

No utilices versiones flotantes, instalaciones globales sin versión, archivos
de configuración temporales, rutas absolutas locales ni credenciales. No
incluyas `node_modules`, artefactos de compilación, secretos ni archivos de
entorno locales en un cambio. Utiliza `npm run format:write` únicamente cuando
quieras corregir intencionalmente el formato configurado del repositorio.

Los cambios documentales que afecten a ambas audiencias deben actualizar las
versiones inglesa y española. Mantén la equivalencia entre ellas y añade
enlaces recíprocos de idioma cuando corresponda.

## Commits

Utiliza [Conventional Commits](https://www.conventionalcommits.org/) en inglés,
con un tipo informativo y, cuando sea útil, un scope. Ejemplos:

```text
docs(contributing): add bilingual contributor guidelines
fix(cli): correct startup error handling
```

Mantén los commits atómicos y limitados a una única intención lógica. No uses
mensajes genéricos como `update files` o `changes`.

## Abrir un pull request

Asocia el trabajo con el issue existente y publica la rama en tu fork:

```bash
git push --set-upstream origin docs/issue-11-contribution-guidelines
```

Abre un pull request desde tu rama hacia `develop`. Las contribuciones normales
no deben dirigirse a `main`; esa rama está reservada para los flujos
documentados de integración fundacional, releases y hotfixes.

En el pull request:

- Utiliza un título y una descripción en inglés.
- Incluye `Related issue: #<number>` para el issue asociado.
- Explica qué cambió, qué queda fuera del alcance y qué validaciones se
  ejecutaron.
- Describe el impacto documental y actualiza ambos idiomas cuando corresponda.
- Completa la lista de comprobación de la plantilla del repositorio.
- Responde a las conversaciones de revisión y actualiza la rama sin reescribir
  el historial compartido.

Las contribuciones ordinarias hacia `develop` utilizan squash merge. El rebase
merge no está permitido. El mantenedor realiza la revisión manual final y tiene
autoridad exclusiva para fusionar; los contribuidores y agentes automatizados
no deben fusionar, habilitar auto-merge, aprobar en nombre del mantenedor,
eludir checks ni publicar directamente en ramas protegidas.

Todos los checks obligatorios de CI deben completarse satisfactoriamente antes
de fusionar cualquier pull request, independientemente del tipo de contribución.
Ejecuta las validaciones locales correspondientes al alcance de tu cambio antes
de solicitar la revisión.

## Calidad, seguridad y conducta

Mantén los cambios enfocados, revisables y coherentes con la arquitectura
actual y las políticas del repositorio. No introduzcas funcionalidades del
producto, dependencias, configuraciones de seguridad ni decisiones
arquitectónicas fuera del alcance del issue.

Los contribuidores y mantenedores deben seguir el [Código de Conducta](code-of-conduct.md).
Reporta las preocupaciones relacionadas con la conducta de forma confidencial
mediante el canal descrito allí. No publiques reportes confidenciales de
conducta en Issues o Discussions públicas.

Reporta las vulnerabilidades mediante la [política de seguridad](../../SECURITY.md)
y GitHub Private Vulnerability Reporting. No publiques detalles de
vulnerabilidades en Issues o Discussions públicas. Para preguntas y propuestas
del proyecto, utiliza el [issue de GitHub](https://github.com/KevinDanielDev/capri/issues)
o la [Discussion](https://github.com/KevinDanielDev/capri/discussions)
correspondiente.

## Términos de contribución

CAPRI no exige actualmente un Contributor License Agreement (CLA) ni un
Developer Certificate of Origin (DCO). Las contribuciones siguen sujetas a la
licencia del proyecto y al proceso de revisión del repositorio.

Para consultar el flujo general del repositorio, revisa la [guía de branching](branching.md),
la [guía de desarrollo](development.md),
la [guía de gobernanza](governance.md),
la [guía de arquitectura](architecture.md) y la
[política de seguridad](../../SECURITY.md).
