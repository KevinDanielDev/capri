# Actualizaciones de dependencias y gestión de vulnerabilidades

[English](../en/dependencies.md) | Español

CAPRI utiliza Dependabot para proponer actualizaciones ordinarias de dependencias del workspace Cargo, GitHub Actions y las herramientas de desarrollo Node.js. La configuración de actualizaciones está separada de la autoridad para publicar releases y responder a vulnerabilidades. Node.js y npm son únicamente herramientas de desarrollo del repositorio; no son dependencias de compilación, ejecución ni distribución de CAPRI.

## Ubicación de la configuración y política actual

El archivo de configuración es `.github/dependabot.yml`. GitHub lee este archivo desde la rama predeterminada del repositorio, que es `main`. Por tanto, el archivo debe integrarse en `main` antes de que Dependabot pueda aplicar su calendario, aunque los pull requests ordinarios de actualización tengan como destino `develop`.

La política es:

- Supervisar el workspace Cargo en la raíz, los workflows bajo `.github/workflows` y el manifiesto de desarrollo Node.js en la raíz.
- Revisar los tres ecosistemas semanalmente.
- Abrir los pull requests ordinarios de actualización de versiones hacia `develop`.
- Mantener deshabilitadas las actualizaciones de seguridad de Dependabot. La configuración no opta por pull requests de actualización de seguridad.
- Mantener `cargo audit` como check obligatorio de Rust CI.
- Conservar la revisión del mantenedor, los checks obligatorios y la estrategia de merge documentada.

`target-branch: develop` se aplica a las actualizaciones ordinarias de versiones. Las actualizaciones de seguridad de GitHub son un comportamiento separado y se dirigen a la rama predeterminada cuando están habilitadas; por eso CAPRI no las habilita como parte de este issue.

## Ecosistemas

La configuración cubre tres ecosistemas:

| Ecosistema       | Directorio | Destino de actualización ordinaria | Propósito                                                     |
| ---------------- | ---------- | ---------------------------------- | ------------------------------------------------------------- |
| `cargo`          | `/`        | `develop`                          | Supervisar los manifiestos del workspace y `Cargo.lock`.      |
| `github-actions` | `/`        | `develop`                          | Supervisar las referencias a actions en `.github/workflows`.  |
| `npm`            | `/`        | `develop`                          | Supervisar las herramientas Node.js exclusivas de desarrollo. |

Los pull requests de Dependabot utilizan los labels ingleses existentes `type: maintenance` y `area: dependencies`, y el prefijo de Conventional Commits `chore(deps)`.

## Flujo de actualizaciones ordinarias

1. Dependabot revisa los tres ecosistemas semanalmente después de que la configuración esté presente en `main`.
2. Un pull request ordinario de actualización de versiones apunta a `develop`.
3. El pull request ejecuta los checks obligatorios de Rust CI, incluido `audit`.
4. El mantenedor revisa el alcance y los resultados de validación e integra una contribución ordinaria mediante squash merge.
5. Las actualizaciones de herramientas de desarrollo npm siguen el mismo flujo de revisión hacia `develop` y no deben introducir dependencias Node.js de ejecución.
6. Las ramas de release y los releases estables continúan regidos por la estrategia de versionado y releases; Dependabot no crea tags ni releases.

Dependabot no recibe autoridad para fusionar pull requests, eludir Rulesets, crear tags, publicar releases ni modificar ramas protegidas.

### Verificación durante la integración fundacional

La verificación operativa queda pendiente hasta que la integración fundacional coloque `.github/dependabot.yml` en `main`. Después, los mantenedores deben verificar que GitHub lee la configuración y que la primera propuesta real de actualización ordinaria apunta a `develop`. Esta verificación es una tarea de la integración fundacional; este issue no crea pull requests artificiales de dependencias.

## Detección y respuesta ante vulnerabilidades

Este issue evalúa los mecanismos de detección de dependencias sin modificar su configuración remota:

- **Dependency graph:** proporciona inventario y relaciones de dependencias que pueden apoyar la detección de vulnerabilidades. El issue de seguridad correspondiente debe habilitarlo y verificarlo; este issue no lo habilita ni modifica.
- **Dependabot alerts:** puede identificar dependencias vulnerables cuando la funcionalidad está disponible y habilitada en el repositorio. El issue de seguridad correspondiente debe habilitar y verificar alerts. Este issue no habilita alerts ni actualizaciones de seguridad de Dependabot, y una alerta no autoriza un cambio automático de código.
- **Cargo Audit:** continúa siendo el check obligatorio `audit` de Rust CI y actualiza la base de datos de avisos RustSec antes de auditar el workspace.

Deshabilitar las actualizaciones de seguridad de Dependabot hace que el mantenedor sea responsable de revisar las alertas disponibles y preparar las correcciones oportunamente. Esta configuración no espera pull requests automáticos de actualización de seguridad.

## Vulnerabilidades que afectan a estable o desarrollo

La respuesta depende de dónde se utilice la versión afectada:

### Vulnerabilidades que afectan a una versión estable

1. El mantenedor confirma el commit estable afectado y su severidad.
2. Crea `hotfix/<description>` desde `main`.
3. Implementa y valida la corrección aprobada más pequeña.
4. Abre un pull request hacia `main` y lo integra manualmente mediante el flujo de hotfix.
5. Si la corrección se publica, aplica las validaciones documentadas de versión patch, tag y release.
6. Sincroniza la corrección de vuelta a `develop` mediante un pull request con merge commit.

### Vulnerabilidades que afectan únicamente al desarrollo

1. Crea una rama `bugfix/` o `chore/` desde `develop`.
2. Implementa la corrección en un pull request dirigido a `develop`.
3. Ejecuta los checks obligatorios, incluido `audit`.
4. Integra la contribución ordinaria mediante squash merge después de la revisión del mantenedor.

El mantenedor debe determinar si una vulnerabilidad afecta al comportamiento estable o únicamente al desarrollo activo. Dependabot no toma esa decisión de release.

## Excepción de actualizaciones de seguridad en la rama predeterminada

Si las actualizaciones de seguridad se reconsideran en el futuro, primero debe revisarse su comportamiento predeterminado en GitHub: los pull requests de actualización de seguridad apuntan a `main`, no a `develop`. Ese cambio requeriría una decisión separada del mantenedor porque afecta al flujo de releases y hotfixes. No debe habilitarse implícitamente añadiendo `target-branch` a la configuración de actualizaciones de versiones.

Hasta que se tome esa decisión, las alerts y `cargo audit` son entradas de detección para la acción del mantenedor, mientras que todas las correcciones siguen el flujo estable o de desarrollo correspondiente.

## Alcance de este issue

Este issue añade la configuración de Dependabot y documenta su política de revisión y gestión de vulnerabilidades. El issue de seguridad correspondiente debe habilitar y verificar Dependency graph y Dependabot alerts. Las actualizaciones de seguridad de Dependabot permanecen deshabilitadas. Este issue no cambia esas configuraciones remotas, modifica manifiestos Cargo, añade dependencias externas, crea releases ni cambia Rulesets del repositorio.
