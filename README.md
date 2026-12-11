# Mercado Libre CLI para agentes de IA

[![Mercado Libre CLI. Consultá stock, ventas y envíos con tu agente de IA.](docs/assets/portada.png)](https://fedeclavero.github.io/mercadolibre-mcp/)

¿Vendés en Mercado Libre? Copiá este pedido y pegalo en tu agente de IA. Necesita poder descargar archivos y ejecutar comandos en tu computadora.

> Conectá mi cuenta de Mercado Libre siguiendo https://github.com/fedeclavero/mercadolibre-mcp/blob/main/docs/AGENT_INSTALL.md. Usá la CLI de Cli-craft. Verificá la descarga y aprovechá mi conexión si ya existe. Guiame para autorizar mi cuenta si hace falta. Mostrame qué publicaciones tienen menos de tres unidades. No cambies nada.

El agente consigue el archivo para tu equipo y comprueba que funciona. Si es la primera vez, te guía para crear una aplicación y autorizarla en Mercado Libre. En Windows 11 la CLI viene compilada con Cli-craft. No necesitás instalar Rust, Node.js, Git, Python ni un servidor MCP.

[Cómo empezar](https://fedeclavero.github.io/mercadolibre-mcp/windows/) · [Seis ejemplos para copiar](https://fedeclavero.github.io/mercadolibre-mcp/ejemplos/) · [Permisos y privacidad](https://fedeclavero.github.io/mercadolibre-mcp/permisos/) · [English](docs/README-en.md)

## Qué podés pedirle a tu IA

| Pedido | Qué revisa el agente |
| --- | --- |
| ¿Qué tengo que reponer? | Publicaciones activas, variantes y stock por ubicación. Puede preparar un CSV local. |
| ¿Dónde está la compra del lunes? | Órdenes del carrito, artículos del paquete, historial y demoras informadas. |
| ¿Qué consultas me quedaron pendientes? | Preguntas, ficha del producto y políticas de tu negocio. Puede preparar borradores. |
| ¿Me sirve esta promoción? | Precios, comisiones estimadas y límites de descuento. Para evaluar la rentabilidad necesita tus costos. |
| ¿Por qué me devolvieron el producto? | Reclamo, motivo y devolución asociada, si están disponibles. |

## Para agentes que ejecutan comandos locales

Leé la [guía de conexión](docs/AGENT_INSTALL.md) o la [skill](SKILL.md). La versión 0.4.0 incluye **75 operaciones**, con 26 consultas nuevas sobre la API de vendedores. Además, hay [15 plantillas de lectura](docs/requests.json) para el comando genérico. La CLI enlaza [Cli-craft](https://github.com/fedeclavero/Cli-craft) en el mismo binario. El catálogo, los esquemas y las simulaciones funcionan sin cuenta. Un chat sin acceso a la computadora no puede ejecutar la CLI por sí solo.

```text
cli-craft-mercadolibre tools -s shipment --fields command,description
cli-craft-mercadolibre describe shipment-history
cli-craft-mercadolibre call shipment-history --arg shipment_id=123 --dry-run
cli-craft-mercadolibre find-tool --arg query=stock
```

[Descargas y SHA-256](https://github.com/fedeclavero/mercadolibre-mcp/releases/latest) · [Buscador de comandos](https://fedeclavero.github.io/mercadolibre-mcp/comandos/) · [Contrato JSON](docs/commands.json) · [Rutas y fuentes](https://fedeclavero.github.io/mercadolibre-mcp/api/) · [Automatizaciones](docs/AUTOMATIZACIONES.md)

En Windows 11 x64 el agente puede descargar [un único ejecutable](https://github.com/fedeclavero/mercadolibre-mcp/releases/latest/download/cli-craft-mercadolibre.exe) y verificarlo con [SHA256SUMS.txt](https://github.com/fedeclavero/mercadolibre-mcp/releases/latest/download/SHA256SUMS.txt). En Windows 11 ARM64 se usa emulación x64. Hay archivos para macOS Intel y Apple Silicon y Linux x86-64. Si usabas `mercadolibre-mcp`, sigue disponible el transporte `serve` y se conservan los nombres `meli_*`, la configuración, los tokens y las reglas locales.

## Antes de modificar la cuenta

La autorización contempla lectura y escritura. La CLI exige `--confirm` para las operaciones de escritura de `call` y sus alias. El agente debe mostrarte el cambio y obtener tu aprobación. La opción es un control del agente y no verifica quién dio permiso. El transporte MCP conserva su comportamiento anterior.

Los archivos locales de configuración, tokens y reglas se guardan sin cifrar en la carpeta del usuario. No pegues claves en el chat. Los resultados pueden llegar al proveedor de tu agente. Consultá [seguridad](SECURITY.md) y [límites de la integración](docs/MANTENIMIENTO.md).

## Desarrollo

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
python3 site/build.py
python3 site/check.py
python3 site/verify_cli.py target/release/mercadolibre-mcp
```

Las pruebas usan datos simulados. El sitio estático se genera desde el mismo contrato de operaciones. El flujo de [integración continua](https://github.com/fedeclavero/mercadolibre-mcp/actions/workflows/ci.yml) prueba los binarios y el ZIP de Windows. Ver [contribuciones](CONTRIBUTING.md) y [cambios](CHANGELOG.md).

Proyecto independiente de Mercado Libre. [Licencia MIT](LICENSE). Cli-craft se distribuye bajo [Apache 2.0](LICENSE-Cli-craft).
