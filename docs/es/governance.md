# Gobernanza

[English](../en/governance.md) | Español

Este documento describe la gobernanza establecida actualmente para el repositorio de CAPRI. No crea compromisos de soporte ni anuncia canales comunitarios que no hayan sido verificados.

## Autoridad del mantenedor

`KevinDanielDev` es el mantenedor actual y conserva la autoridad exclusiva para fusionar. El mantenedor define el alcance del producto, las decisiones arquitectónicas, las políticas del repositorio, la autorización de releases y la aceptación de pull requests.

La revisión manual del mantenedor es un punto de control del flujo del proyecto y se distingue de la aprobación formal de GitHub. El único mantenedor no puede aprobar formalmente sus propios pull requests mediante GitHub, pero puede revisarlos y fusionarlos cuando los checks y las reglas del repositorio lo permitan.

## Flujo del repositorio

El desarrollo normal apunta a `develop` mediante pull requests. `main` está reservada para la integración fundacional, releases aprobados y hotfixes de emergencia descritos en la [guía de branching](branching.md). No se debe realizar force push ni reescribir el historial compartido.

Los agentes automatizados y los colaboradores deben trabajar dentro del alcance de un issue aprobado, conservar los requisitos de validación del repositorio y respetar la autoridad del mantenedor sobre los merges.

## Canales de comunicación y soporte

Utiliza [GitHub Issues](https://github.com/KevinDanielDev/capri/issues) para
errores, propuestas, trabajo planificado y solicitudes de documentación.
Utiliza [GitHub Discussions](https://github.com/KevinDanielDev/capri/discussions)
para preguntas, conversaciones y propuestas de la comunidad.

Reporta las vulnerabilidades de seguridad mediante [GitHub Private Vulnerability
Reporting](../../SECURITY.md). Reporta exclusivamente las preocupaciones
confidenciales de conducta mediante
[capri.opensource@gmail.com](mailto:capri.opensource@gmail.com), como se
describe en el [Código de Conducta](code-of-conduct.md). No publiques reportes
de seguridad ni reportes confidenciales de conducta en Issues o Discussions
públicos.

Estos canales no crean un tiempo de respuesta garantizado, un compromiso de nivel de servicio, un acuerdo de financiación ni una promesa de que toda contribución será aceptada.

## Seguridad y conducta

Los reportes de seguridad y conducta siguen políticas separadas. La [política
de seguridad](../../SECURITY.md) cubre las vulnerabilidades, mientras que el
[Código de Conducta](code-of-conduct.md) cubre las preocupaciones confidenciales
de conducta.
