# Política de versionado y releases

[English](../en/releases.md) | Español

Este documento define cómo CAPRI pasa de la rama `develop`, integrada continuamente, a una versión estable y publicada. Se aplica a los releases de producto y a los hotfixes aprobados; no convierte el bootstrap del repositorio ni la integración fundacional en un release de producto.

## Estado actual

CAPRI se encuentra en la etapa `0.y.z` de desarrollo. El workspace declara actualmente `0.1.0`, pero todavía no existe un release de producto. El primer release de producto se planifica como `v0.1.0 — The Awakening` cuando el mantenedor lo autorice. La versión no debe incrementarse automáticamente y este issue de documentación no crea ese tag ni ese release.

El workspace se versiona intencionalmente desde una única fuente de verdad:

```toml
[workspace.package]
version = "0.1.0"
```

Cada crate de CAPRI utiliza `version.workspace = true`. Un release modifica `workspace.package.version` en la raíz; los manifiestos de los crates deben seguir heredando ese valor. Así, los crates de CLI, orquestación y cognición mantienen una única versión de release sin introducir versionado independiente.

La versión de Cargo es una versión declarada del proyecto, no una prueba de que se haya publicado un release de producto. Una versión se convierte en un release oficial únicamente después de integrar el commit autorizado en `main`, crear el tag correspondiente y publicar el GitHub Release.

## Semantic Versioning

CAPRI sigue [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) con el formato de tags `vMAJOR.MINOR.PATCH`:

| Cambio                                                 | Componente de versión | Política de CAPRI                                                                      |
| ------------------------------------------------------ | --------------------- | -------------------------------------------------------------------------------------- |
| Cambio incompatible en el comportamiento o API pública | `MAJOR`               | Incrementar cuando se rompa intencionalmente la compatibilidad estable.                |
| Capacidad compatible hacia atrás                       | `MINOR`               | Incrementar por funcionalidad compatible o una adición pública relevante.              |
| Corrección compatible hacia atrás                      | `PATCH`               | Incrementar por correcciones de bugs, seguridad y correcciones exclusivas del release. |

Mientras la versión mayor sea `0`, la API y el comportamiento públicos pueden cambiar entre versiones menores. La declaración `0.1.0` es la primera versión de producto planificada; no demuestra que el commit de bootstrap sea publicable. Una vez publicada una versión, su contenido y el destino de su tag se consideran inmutables. Las correcciones requieren una nueva versión en lugar de mover un tag existente.

## Bootstrap, integración fundacional y releases de producto

Estos eventos son deliberadamente diferentes:

1. **Bootstrap inicial:** el primer commit del workspace Rust pudo entrar directamente en `main` como una operación excepcional de configuración del repositorio. No es un release de producto y nunca debe recibir el tag `v0.1.0`.
2. **Integración fundacional:** después de completar los demás issues de infraestructura del repositorio, `develop` se integra en `main` mediante un pull request, checks exitosos y un merge commit del mantenedor. La segunda fase aplazada del issue #5 se completa como parte de esta integración. No crea cambio de versión, tag ni GitHub Release.
3. **Release de producto:** una rama versionada de release se integra en `main`, el mantenedor verifica el commit estable resultante y crea el tag y el GitHub Release correspondientes.

La integración fundacional debe terminar antes de considerar el primer release de producto. El proceso futuro de releases no debe utilizar un push ordinario hacia `develop` como señal de release.

## Proceso de release

El mantenedor tiene autoridad exclusiva para iniciar y autorizar un release oficial y crear su tag de versión. Después de esa autorización, GitHub Actions puede ejecutar la publicación previamente autorizada del GitHub Release.

### Preparación

1. Crea `release/<version>` desde el `develop` actual, donde `<version>` es la versión del workspace sin la `v` inicial, por ejemplo `release/0.1.0`.
2. Actualiza `workspace.package.version` en la raíz y las notas o documentación del release como un cambio coherente. Mantén todos los manifiestos de los crates en `version.workspace = true`.
3. Confirma que la versión cumple `MAJOR.MINOR.PATCH` y coincide con el tag previsto `v<version>`.
4. Ejecuta los checks obligatorios de Rust CI y revisa el diff completo. La preparación del release no debe publicar en crates.io, un registro de contenedores u otra plataforma de distribución externa sin aprobación independiente.
5. Abre un pull request desde la rama de release hacia `main`. El PR debe identificar el issue autorizado y la versión exacta.

### Validación previa al tag

El tag no debe crearse hasta que se cumplan todas estas comprobaciones:

- El commit candidato es el merge commit producido por el pull request de release autorizado hacia `main`, o el merge commit autorizado de un hotfix para un release patch.
- La versión del workspace leída desde `Cargo.toml` coincide exactamente con la versión del tag previsto.
- El workflow de CI posterior al merge terminó correctamente para el commit candidato de `main`.
- El tag `vMAJOR.MINOR.PATCH` previsto todavía no existe.
- El commit candidato está en el historial first-parent de `main`. Una comprobación de ancestría normal como `git merge-base --is-ancestor` es útil, pero por sí sola no es suficiente.
- La asociación mediante la API de GitHub entre el commit candidato y el pull request autorizado confirma la rama base, la rama de origen, el merge commit y el estado merged esperado.

En un release normal, se espera que el candidato sea el tip verificado de `main` después del merge del release. En un hotfix, es el tip verificado después del merge del hotfix aprobado. El mantenedor debe registrar el pull request y el commit correspondiente antes de crear el tag.

El merge del release utiliza un merge commit para preservar el historial estable. No se permite rebase merge. El Ruleset de `main` y el flujo documentado de integración fundacional/release deben permitir esta integración manual del mantenedor sin bypass rutinario.

### Validación del tag y posterior

Después de que el mantenedor cree el tag, la validación debe repetirse en lugar de inferirse del comando de creación:

- Resuelve `vMAJOR.MINOR.PATCH` y verifica que apunta al commit previsto. Los tags anotados deben desreferenciarse hasta el commit final antes de compararlos.
- Lee la versión del workspace en el commit etiquetado y verifica que coincide exactamente con el tag.
- Confirma que el commit etiquetado continúa en `main` y aparece en su historial first-parent.
- Vuelve a confirmar la asociación con el pull request autorizado de release o hotfix y su merge commit.
- Verifica que la automatización del release adjuntó el ejecutable Linux y el checksum SHA-256 esperados únicamente después de completar las validaciones.

Si alguna validación falla, no muevas ni elimines el tag. Trata la versión como no utilizable y prepara una nueva versión patch después de corregir la causa. Los tags y releases publicados no se reescriben.

## Hotfixes

1. Crea `hotfix/<description>` desde el tip actual de `main`.
2. Realiza la corrección aprobada más pequeña y actualiza la versión patch del workspace cuando la corrección se publique.
3. Abre un pull request hacia `main`, ejecuta los checks aplicables e intégralo manualmente mediante un merge commit.
4. Ejecuta la misma validación previa y posterior al tag que para un release normal, asociando el tag con el pull request autorizado del hotfix.
5. Sincroniza el hotfix desde `main` hacia `develop` mediante un pull request con merge commit cuando el cambio todavía no esté presente allí.

Los hotfixes no eluden la revisión, los checks obligatorios, la validación del tag ni la autoridad del mantenedor sobre los releases.

## Protección de tags

El repositorio utilizará dos Rulesets activos e independientes para los tags de versión que coincidan con `refs/tags/v*`:

- **`CAPRI — protect version tag creation`:** requiere la regla de creación. El único bypass previsto es el actor `User` de GitHub del mantenedor para la operación explícita de crear el tag. Los tipos de actor aceptados por GitHub deben verificarse al aplicar el Ruleset; el repositorio no debe sustituir silenciosamente el actor por `RepositoryRole` si GitHub rechaza el payload `User`.
- **`CAPRI — protect version tag immutability`:** requiere las reglas `update` y `deletion`, sin bypass actors. Un tag de versión publicado no puede moverse ni eliminarse.

Estos Rulesets son propuestas para la etapa de administración del repositorio y no se crean mediante este issue de documentación. Su JSON definitivo debe ser aceptado y verificado mediante la API de GitHub antes de que el trabajo de releases dependa de ellos. El bypass de creación del tag no autoriza seleccionar la versión, publicar el release ni modificar `main`; esas operaciones siguen bajo control del mantenedor y sujetas al flujo de release.

## GitHub Releases e integridad de artefactos

La futura automatización del release adjuntará el ejecutable Linux `capri` y su checksum SHA-256 a un GitHub Release. El nombre `capri-cli` se mantiene como nombre del crate. Las notas del release identificarán el tag exacto, el commit, la versión del workspace, los resultados de validación y la plataforma del artefacto. CAPRI no publica en crates.io, registros de contenedores ni plataformas de distribución externas sin aprobación explícita del mantenedor.

La inmutabilidad del tag Git y la inmutabilidad del release son controles distintos:

- Un Ruleset de tags impide mover o eliminar la referencia Git `v*`.
- GitHub Immutable Releases impide cambiar los artefactos de un release publicado y su tag asociado mientras el release exista. GitHub lo expone como una capacidad del repositorio o de la organización; el repositorio actual la reporta deshabilitada y este issue no la activa. Su habilitación se evaluará durante el issue #15 junto con el flujo de publicación mediante borradores. Si se habilita, el workflow debe crear un borrador, adjuntar y verificar todos los artefactos, y publicarlo únicamente cuando el borrador esté completo.

Si un release es incorrecto, publica una nueva versión correctiva. No sustituyas artefactos, muevas tags ni elimines historial para reparar un release publicado.

## Automatización futura de releases

El issue #15 implementará la automatización activada por tags. Debe ejecutarse únicamente para eventos `push` que coincidan con `v*`, nunca para pushes ordinarios a `develop`, y debe mantener independientes estas responsabilidades:

| Job        | Responsabilidad                                                                                                                                                           | Permiso mínimo de `GITHUB_TOKEN` |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------- |
| `validate` | Validar el tag, la versión del workspace, el historial estable de `main`, la asociación first-parent/PR y las precondiciones del release.                                 | `contents: read`                 |
| `build`    | Compilar el ejecutable Linux con dependencias bloqueadas y producir el checksum como artefacto.                                                                           | `contents: read`                 |
| `publish`  | Consumir los artefactos ya validados y construidos, crear el GitHub Release únicamente cuando los checks autorizados sean exitosos y adjuntar los artefactos y las notas. | `contents: write`                |

El workflow debe declarar `contents: read` en el nivel superior y otorgar `contents: write` únicamente al job `publish`. El job `publish` no debe compilar código del proyecto con permisos de escritura. Debe depender de los jobs `validate` y `build` exitosos y no debe recibir permisos de escritura no relacionados, como `pull-requests`, `checks`, `actions`, `packages` o `id-token`.

El workflow no crea el tag oficial. El mantenedor crea el tag únicamente después de completar las comprobaciones previas al tag y la integración autorizada en `main`.

## Recuperación y rollback

La preparación de un release puede corregirse en la rama de release antes de integrar su pull request. Después de que exista un merge o un tag, el camino seguro es:

1. Detener la publicación si falla una validación.
2. Conservar el commit y el tag existentes para mantener la trazabilidad.
3. Preparar una nueva versión patch desde el historial estable corregido.
4. Repetir el proceso de release y validación con un nuevo pull request y tag autorizados.

Eliminar un tag, moverlo, editar artefactos publicados o publicar desde `develop` no es una estrategia de rollback.

## Alcance de este issue

Este issue establece la política de releases y su documentación equivalente en inglés y español. No modifica `Cargo.toml`, crea un tag o GitHub Release, aplica Rulesets de tags, implementa el workflow de releases, publica artefactos ni inicia un milestone de producto. Esas operaciones requieren sus issues aprobados y autorización explícita del mantenedor.
