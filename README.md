# Mercado Libre CLI para agentes de IA

[![Mercado Libre CLI. Consultá stock, ventas y envíos con tu agente de IA.](docs/assets/portada.png)](https://erwin-rs.github.io/mercadolibre-cli/)

¿Vendés en Mercado Libre? Copiá este pedido y pegalo en tu agente de IA. Necesita poder descargar archivos y ejecutar comandos en tu computadora.

> Conectá mi cuenta de Mercado Libre siguiendo https://github.com/erwin-rs/mercadolibre-cli/blob/main/docs/AGENT_INSTALL.md. Usá el comando mercadolibre. Verificá la descarga y aprovechá mi conexión si ya existe. Guiame para autorizar mi cuenta si hace falta. Mostrame qué publicaciones tienen menos de tres unidades. No cambies nada.

El agente consigue el archivo para tu equipo y comprueba que funciona. Si es la primera vez, te guía para crear una aplicación y autorizarla en Mercado Libre. La CLI funciona con un único ejecutable en Windows 11, macOS y Linux. No necesitás instalar Rust, Node.js, Git, Python ni un servidor MCP.

[Cómo empezar](https://erwin-rs.github.io/mercadolibre-cli/windows/) · [Seis ejemplos para copiar](https://erwin-rs.github.io/mercadolibre-cli/ejemplos/) · [Permisos y privacidad](https://erwin-rs.github.io/mercadolibre-cli/permisos/) · [English](docs/README-en.md)

## Qué podés pedirle a tu IA

| Pedido | Qué revisa el agente |
| --- | --- |
| ¿Qué tengo que reponer? | Publicaciones activas, variantes y stock por ubicación. Puede preparar un CSV local. |
| ¿Dónde está la compra del lunes? | Órdenes del carrito, artículos del paquete, historial y demoras informadas. |
| ¿Qué consultas me quedaron pendientes? | Preguntas, ficha del producto y políticas de tu negocio. Puede preparar borradores. |
| ¿Me sirve esta promoción? | Precios, comisiones estimadas y límites de descuento. Para evaluar la rentabilidad necesita tus costos. |
| ¿Por qué me devolvieron el producto? | Reclamo, motivo y devolución asociada, si están disponibles. |

## Para agentes que ejecutan comandos locales

Leé la [guía de conexión](docs/AGENT_INSTALL.md) o la [skill](SKILL.md). La versión 0.5.4 incluye **75 comandos directos** con parámetros tipados, errores RFC 9457 JSON por `stderr` con códigos de salida semánticos (`0`–`6`), `--format json|ndjson|toon|plain`, presupuesto estricto `--max-bytes` (incluye metadatos y salto final, mínimo 19 bytes en lecturas y simulaciones, 64 en escrituras) y TLS con `ring` sin CMake (conformidad **Cli-craft 0.5.0 Gold 8/8**). Además, hay [15 plantillas de lectura](docs/requests.json) para el comando genérico. La CLI se compila y se ejecuta sin Cli-craft. Cada comando llama directamente al código Rust de la integración. El catálogo, los esquemas y las simulaciones funcionan sin cuenta. Un chat sin acceso a la computadora no puede ejecutar la CLI por sí solo.

```text
mercadolibre tools -s shipment --fields command,description
mercadolibre schema shipment-history
mercadolibre shipment-history --shipment-id 123 --dry-run
mercadolibre find-tool --query stock
```

[Descargas y SHA-256](https://github.com/erwin-rs/mercadolibre-cli/releases/latest) · [Buscador de comandos](https://erwin-rs.github.io/mercadolibre-cli/comandos/) · [Contrato JSON](docs/commands.json) · [Rutas y fuentes](https://erwin-rs.github.io/mercadolibre-cli/api/) · [Automatizaciones](docs/AUTOMATIZACIONES.md)

En Windows 11 x64 el agente puede descargar [un único ejecutable](https://github.com/erwin-rs/mercadolibre-cli/releases/latest/download/mercadolibre.exe) y verificarlo con [SHA256SUMS.txt](https://github.com/erwin-rs/mercadolibre-cli/releases/latest/download/SHA256SUMS.txt). En Windows 11 ARM64 se usa emulación x64. Hay archivos para macOS Intel y Apple Silicon y Linux x86-64. Si usabas `mercadolibre-mcp`, sigue disponible el transporte `serve` y se conservan los nombres `meli_*`, la configuración, los tokens y las reglas locales.

## Si ya usabas MCP o la CLI 0.4

Pedile al agente que [actualice el ejecutable](docs/AGENT_INSTALL.md) y conserve tu carpeta de estado. La CLI aprovecha la autorización existente. Podés seguir usando `mercadolibre-mcp`, `cli-craft-mercadolibre` o `mercadolibre-tools` como nombres del ejecutable. Siguen disponibles `tools`, `describe`, `call`, los comandos `meli_*` y sus alias `meli-*`.

## Antes de modificar la cuenta

La autorización contempla lectura y escritura. La CLI exige `--confirm` (alias `--yes`) para las escrituras mediante comandos directos y `call`. El agente debe mostrarte el cambio y obtener tu aprobación. La opción es un control del agente y no verifica quién dio permiso. El transporte MCP conserva su comportamiento anterior.

Los archivos locales de configuración, tokens y reglas se guardan sin cifrar en la carpeta del usuario. No pegues claves en el chat. Los resultados pueden llegar al proveedor de tu agente. Consultá [seguridad](SECURITY.md) y [límites de la integración](docs/MANTENIMIENTO.md).

## Desarrollo

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
python3 site/build.py
python3 site/check.py
python3 site/verify_cli.py target/release/mercadolibre
```

Las pruebas usan datos simulados. El sitio estático se genera desde el mismo contrato de operaciones. El flujo de [integración continua](https://github.com/erwin-rs/mercadolibre-cli/actions/workflows/ci.yml) prueba los binarios y el ZIP de Windows. Ver [contribuciones](CONTRIBUTING.md) y [cambios](CHANGELOG.md).

Proyecto independiente de Mercado Libre. [Licencia MIT](LICENSE). El mapa de opciones y el contrato Agent-First siguen [Cli-craft 0.5.0](https://github.com/erwin-rs/Cli-craft). Las funciones de formato adaptadas de ese proyecto conservan su [licencia Apache 2.0](LICENSE-Cli-craft).

El presupuesto de `--max-bytes` incluye el salto final y los metadatos. Usá al menos 19 bytes para lecturas o simulaciones y 64 para escrituras. Un límite menor devuelve `OUTPUT_BUDGET_TOO_SMALL` antes de ejecutar la operación. Si una lectura devuelve `truncated`, reducí los campos o pedí una página menor.

Si Mercado Libre completó una escritura y falla la salida, la CLI devuelve `OUTPUT_AFTER_SUCCESS` con `error.details.backend_succeeded: true` y `retryable: false`. Si la respuesta se trunca, el comprobante conserva ambos indicadores. En los dos casos, **no repitas la escritura**. Verificá el resultado con una consulta de solo lectura.
