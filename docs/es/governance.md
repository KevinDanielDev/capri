# Gobernanza

[English](../en/governance.md) | Español

Este documento describe la gobernanza establecida actualmente para el repositorio de CAPRI. No crea compromisos de soporte ni anuncia canales comunitarios que no hayan sido verificados.

## Autoridad del mantenedor

`KevinDanielDev` es el mantenedor actual y conserva la autoridad exclusiva para fusionar. El mantenedor define el alcance del producto, las decisiones arquitectónicas, las políticas del repositorio, la autorización de releases y la aceptación de pull requests.

La revisión manual del mantenedor es un punto de control del flujo del proyecto y se distingue de la aprobación formal de GitHub. El único mantenedor no puede aprobar formalmente sus propios pull requests mediante GitHub, pero puede revisarlos y fusionarlos cuando los checks y las reglas del repositorio lo permitan.

## Flujo del repositorio

El desarrollo normal apunta a `develop` mediante pull requests. `main` está reservada para la integración fundacional, releases aprobados y hotfixes de emergencia descritos en la [guía de branching](branching.md). No se debe realizar force push ni reescribir el historial compartido.

Los agentes automatizados y los colaboradores deben trabajar dentro del alcance de un issue aprobado, conservar los requisitos de validación del repositorio y respetar la autoridad del mantenedor sobre los merges.

## Canales de comunicación

Utiliza [GitHub Issues](https://github.com/KevinDanielDev/capri/issues) para el trabajo del proyecto, defectos y solicitudes de documentación. Utiliza [GitHub Discussions](https://github.com/KevinDanielDev/capri/discussions) para preguntas y conversaciones sobre el proyecto.

Estos canales no crean un tiempo de respuesta garantizado, un compromiso de nivel de servicio, un acuerdo de financiación ni una promesa de que toda contribución será aceptada.

## Seguridad y conducta

Las vulnerabilidades de seguridad deben seguir la [política de seguridad](../../SECURITY.md) y no deben divulgarse mediante Issues o Discussions públicos. Los reportes de conducta seguirán el proceso del Código de Conducta del proyecto cuando esa política esté disponible.

Las políticas detalladas de contribución, conducta y soporte se están estableciendo en sus respectivos issues del repositorio.
