# Desarrollo

[English](../en/development.md) | Español

Esta guía describe el flujo reproducible de desarrollo actual. Cubre el workspace Rust existente y las herramientas Node.js utilizadas únicamente para validar la documentación del repositorio.

## Requisitos

- Linux es la plataforma inicial de desarrollo y CI soportada.
- Rust se instala mediante el toolchain declarado en `rust-toolchain.toml`.
- Node.js se instala utilizando `.node-version`.
- npm utiliza la versión declarada por `package.json` mediante `packageManager`.

Node.js y npm son únicamente herramientas de desarrollo. No son dependencias de compilación, ejecución ni distribución de CAPRI.

## Clonar y ejecutar

```bash
git clone https://github.com/KevinDanielDev/capri.git
cd capri
git switch develop
cargo run -p capri-cli
```

El ejecutable actual inicializa las fronteras del workspace y termina. Todavía no proporciona comportamiento de IA implementado.

## Herramientas documentales

Instala las herramientas de desarrollo versionadas exactas sin ejecutar scripts de ciclo de vida:

```bash
npm ci --ignore-scripts
```

Comprueba el formato y el Markdown sin modificar archivos:

```bash
npm run validate
```

Aplica las correcciones de formato configuradas en el repositorio cuando actualices documentación de forma intencional:

```bash
npm run format:write
```

## Validación de Rust

Ejecuta las comprobaciones bloqueadas existentes del workspace:

```bash
cargo check --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Actualmente el comando de tests termina correctamente sin tests unitarios implementados. Un comando de tests exitoso no demuestra que exista cobertura del producto.

## Auditoría de dependencias

Instala la versión fijada de cargo-audit cuando todavía no esté disponible:

```bash
cargo install cargo-audit --version 0.23.0 --locked
```

Ejecuta la auditoría con el ejecutable instalado:

```bash
cargo audit
```

El workflow de Rust CI actualiza la base de datos de RustSec antes de auditar. No añadas cargo-audit como dependencia del workspace.

## Expectativas documentales

Los cambios de documentación deben actualizar las versiones inglesa y española cuando el tema corresponda a ambos idiomas. Utiliza la configuración y los comandos versionados del repositorio; no dependas de versiones flotantes, instalaciones globales, configuraciones temporales ni rutas específicas del entorno.

La guía detallada de contribución, la gobernanza, los releases, la gestión de dependencias y los reportes de seguridad se documentan por separado y se enlazan desde el README del proyecto.
