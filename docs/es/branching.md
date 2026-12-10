# Ramas y pull requests

[English](../en/branching.md) | Español

CAPRI utiliza un proceso inspirado en Git Flow. El repositorio mantiene `main` estable y utiliza `develop` para la integración continua y el desarrollo en curso.

## Ramas permanentes

| Rama      | Propósito                                                            | Fuente normal de cambios                                                                     |
| --------- | -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `main`    | Versiones estables publicadas y correcciones de emergencia aprobadas | Pull requests de integración fundacional, releases y hotfixes                                |
| `develop` | Integración continua y desarrollo en curso                           | Pull requests de funcionalidades, correcciones, documentación, refactors, mantenimiento y CI |

Todos los cambios normales deben utilizar pull requests. El bootstrap inicial del workspace fue la única excepción autorizada de push directo a `main`. No se permite realizar force push ni reescribir el historial compartido.

## Ramas temporales

Crea las ramas temporales desde la rama que recibirá el trabajo. Utiliza uno de estos prefijos:

| Prefijo     | Uso                                                               |
| ----------- | ----------------------------------------------------------------- |
| `feature/`  | Una nueva capacidad para usuarios o mantenedores                  |
| `bugfix/`   | Corrección de un defecto que no pertenece a un release            |
| `hotfix/`   | Corrección urgente basada en `main`                               |
| `docs/`     | Trabajo exclusivo de documentación                                |
| `refactor/` | Reestructuración interna sin cambio intencional de comportamiento |
| `chore/`    | Trabajo de mantenimiento o del repositorio                        |
| `ci/`       | Integración continua o automatización                             |
| `release/`  | Preparación de un release estable                                 |

Utiliza un nombre breve en inglés que identifique el issue o el propósito, por ejemplo `docs/issue-4-pull-request-workflow`.

## Desarrollo normal

1. Selecciona o crea un issue con objetivo, alcance y criterios de aceptación claros.
2. Actualiza la rama local `develop` desde `origin/develop`.
3. Crea una rama temporal desde la rama `develop` actualizada.
4. Implementa únicamente el trabajo cubierto por el issue.
5. Utiliza Conventional Commits en inglés, como `docs(workflow): document pull request process`.
6. Ejecuta las validaciones relevantes de formato, linting, tests, auditoría y documentación.
7. Abre un pull request hacia `develop`, vincula el issue y completa la plantilla de pull request.
8. Atiende los comentarios de revisión y mantén la rama actualizada sin reescribir el historial compartido.

Las contribuciones ordinarias hacia `develop` utilizan squash merge. Los commits atómicos facilitan la revisión del pull request, aunque el squash merge los consolide en el cambio integrado. El rebase merge no está permitido.

## Integración fundacional

Después de completar los issues de infraestructura del repositorio, el estado fundacional se integra desde `develop` hacia `main` mediante un pull request excepcional. Esta integración:

1. Requiere un pull request desde `develop` hacia `main`.
2. Requiere que todas las validaciones aplicables sean exitosas.
3. Requiere un merge manual del mantenedor.
4. Utiliza un merge commit para preservar el historial de la integración fundacional.
5. No crea una versión del producto, un tag ni un GitHub Release.

Esto es distinto del bootstrap inicial, que fue la única excepción de push directo, y de los releases futuros, que utilizan una rama de release y un tag de versión.

## Releases

[Consulta la guía detallada de versionado y releases](releases.md).

1. Crea una rama `release/<version>` desde `develop`.
2. Valida la versión del workspace, la documentación, las notas del release y todos los checks obligatorios de CI.
3. Abre un pull request desde la rama de release hacia `main`.
4. Integra el release mediante un merge commit para preservar su historial.
5. Crea el tag `vMAJOR.MINOR.PATCH` correspondiente y el GitHub Release únicamente después de que el mantenedor verifique el release.
6. Sincroniza los cambios del release desde `main` hacia `develop` mediante un pull request utilizando un merge commit.

Los releases estables no deben publicarse a partir de pushes ordinarios hacia `develop`.

## Hotfixes

Crea `hotfix/<description>` desde `main`. Abre un pull request hacia `main` para la corrección urgente e intégralo mediante un merge commit. Cuando el cambio todavía no esté representado en `develop`, abre un pull request correspondiente hacia `develop` y sincronízalo mediante un merge commit. El mantenedor verifica ambas integraciones y mantiene sincronizadas las ramas.

## Requisitos de los pull requests

Todo pull request debe:

- Apuntar a `develop` para el trabajo normal.
- Apuntar a `main` únicamente para la integración fundacional, un release aprobado o un hotfix de emergencia.
- Vincular un issue existente y explicar el alcance y el trabajo fuera de alcance.
- Describir los resultados de validación y el impacto documental.
- Utilizar inglés para el título, la descripción y las convenciones del repositorio.
- Actualizar la documentación inglesa y española cuando el cambio afecte a ambas versiones.
- No incluir credenciales, secretos, configuración local ni artefactos de compilación.
- Utilizar squash merge para contribuciones ordinarias hacia `develop` y merge commits para integraciones fundacionales, releases, hotfixes y sincronizaciones.

El rebase merge no está permitido. No se permite realizar force push ni reescribir el historial de ramas compartidas. Los colaboradores deben resolver las conversaciones de revisión y no deben eludir checks fallidos ni protecciones.

## Revisión y autoridad del mantenedor

La revisión manual del mantenedor es un punto de control del flujo del proyecto y se distingue de una aprobación formal de GitHub. El único mantenedor, `@KevinDanielDev`, no puede aprobar formalmente sus propios pull requests mediante GitHub. Aun así, el mantenedor puede realizar la revisión manual requerida y fusionar el pull request cuando los checks aplicables y las reglas del repositorio lo permitan. Los requisitos de revisión deben evolucionar cuando se incorporen más mantenedores.

El mantenedor tiene autoridad exclusiva para fusionar. Los colaboradores y agentes automatizados no deben fusionar pull requests, aprobar en nombre del mantenedor, habilitar auto-merge, hacer push directo a ramas protegidas, realizar force push, eludir checks, ni cerrar issues antes de verificar y autorizar el cumplimiento de sus criterios de aceptación.

## Responsabilidades de la automatización

Los agentes automatizados trabajan sobre un único issue seleccionado explícitamente cada vez. Mantienen los cambios de implementación localmente hasta que el mantenedor autoriza explícitamente los commits revisados y los pasos de publicación. Esa autorización aplica únicamente al issue y a los cambios revisados; los cambios nuevos requieren una nueva revisión.
