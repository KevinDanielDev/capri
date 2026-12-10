# Arquitectura

[English](../en/architecture.md) | Español

Este documento describe la arquitectura que existe actualmente en el repositorio. Las capacidades futuras de IA no se presentan intencionalmente como componentes implementados.

## Estructura del workspace

CAPRI es un workspace de Rust con tres crates:

| Crate             | Tipo       | Responsabilidad actual                                                                            |
| ----------------- | ---------- | ------------------------------------------------------------------------------------------------- |
| `capri-cli`       | Binario    | Proporciona la entrada actual de línea de comandos e inicia el flujo de inicialización del core.  |
| `capri-core`      | Biblioteca | Proporciona la frontera actual de inicialización de la aplicación e invoca el crate de cognición. |
| `capri-cognition` | Biblioteca | Proporciona el placeholder actual de inicialización de cognición.                                 |

El workspace utiliza Rust Edition 2024, Cargo resolver 3, versionado unificado del workspace y licencia Apache-2.0. Actualmente los crates no tienen dependencias externas de Rust.

## Dirección de dependencias

La dirección actual de dependencias es unidireccional:

```text
capri-cli → capri-core → capri-cognition
```

`capri-cli` depende de `capri-core`, y `capri-core` depende de `capri-cognition`. El crate de cognición no depende de los otros crates de CAPRI.

## Flujo actual de inicialización

1. `capri-cli` llama a `capri_core::initialize()` desde su función `main`.
2. `capri-core` imprime su mensaje de inicialización y llama a `capri_cognition::initialize()`.
3. `capri-cognition` imprime su mensaje de inicialización y termina.

Por tanto, ejecutar `cargo run -p capri-cli` demuestra las fronteras y el orden de inicialización actuales de los crates, pero todavía no inicia un sistema de IA ni se conecta a un modelo.

## Límites actuales

El repositorio todavía no implementa integración de modelos, conversaciones, memoria, consciencia del sistema, comportamiento proactivo, interacción por voz, automatización, observabilidad ni cargas de trabajo distribuidas. Estas capacidades siguen siendo direcciones futuras y requieren issues revisados y decisiones arquitectónicas independientes.
