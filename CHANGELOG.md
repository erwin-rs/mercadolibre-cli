# Changelog

## Sin publicar

Migración a **Cli-craft 0.6.0** (`generator_version: "0.6.0"`). Los comandos, las opciones y los esquemas de entrada no cambian.

### Cambios que te pueden afectar

- Los errores de la API ya no salen todos como `OPERATIONAL_ERROR` con código `1`. Ahora son `HTTP_<estado>` con `3` (400 y 422), `4` (401 y 403), `5` (408, 425, 429 y 5xx), `6` (404 y 410) o `1` (el resto). La falta de autorización es `AUTH_ERROR` (`4`) y un corte de red es `NETWORK_ERROR` (`5`).
- En una escritura, `5` nunca es `retryable`: consultá el estado remoto antes de repetir.
- `--out` ya no reemplaza un archivo existente. En lecturas, agregá `--yes` para reemplazarlo. En escrituras, elegí un archivo nuevo. El rechazo (`OUTPUT_EXISTS`) ocurre antes de llamar a Mercado Libre.
- `destructive` es `null` si una herramienta no declara su efecto (hoy todas lo declaran).

### Corregido

- `retry_after_ms` respeta la cabecera `Retry-After`.
- Los errores conservan la explicación de la API (`message` y `cause`) en `error.details`, con un tope de tamaño.
- El comprobante de una escritura conserva las demás referencias en `ids` (por ejemplo `picture_id`, o el `id` dentro de `data`).
- Una lista cortada por `--max-bytes` informa `next_offset`.
- Si la API repite en una respuesta el token o el Client Secret propios, se muestran como `[REDACTED]`.
- `--out` ya no deja un archivo `.nombre.lock` al lado.
- `schema --search` y `tools --search` aceptan varias palabras.

## 0.5.4

- Actualizado el contrato Agent-First y sus metadatos a **Cli-craft 0.5.0** (`agent-first-cli-2026`, auditoría `cli-craft audit run` en banda **Gold 8/8**):
  - `version` y `--version --json` (además de `-V --json` y `--json --version`) exponen `"generator_version": "0.5.0"`.
  - El truncado progresivo de `--max-bytes` conserva `size_hint` y `recovery_hint` incluso en presupuestos ajustados (`120` y `80` bytes) antes de degradar a `{"truncated":true}`.
  - Documentación, `SKILL.md`, `llms.txt` y sitio estático de GitHub Pages actualizados para **Cli-craft 0.5.0** con instrucciones nativas sin compiladores para Windows 11, macOS y Linux.

## 0.5.3

- Si Mercado Libre completó una escritura y falla la salida, la CLI devuelve `OUTPUT_AFTER_SUCCESS` con código de salida `1`. Tanto el error como el comprobante de una respuesta truncada incluyen `backend_succeeded: true` y `retryable: false`. Verificá el resultado con una lectura y evitá repetir el cambio.
- Antes de ejecutar una escritura, la CLI rechaza un `--fields` vacío o un límite de `--max-bytes` inferior a 64. Para lecturas y simulaciones, el mínimo sigue siendo 19 bytes.
- CI ejecuta las pruebas de macOS en Intel y compila el ejecutable y las pruebas de Apple Silicon desde ese equipo. Verifica la arquitectura ARM64 antes de empaquetar el ejecutable.

## 0.5.2

- Actualizado el contrato de presupuesto de salida a **Cli-craft 0.4**:
  - `--max-bytes` contabiliza estrictamente los metadatos de truncado y el salto de línea final tanto en JSON como en NDJSON (incluyendo salidas de comandos directos, `schema` y `tools`).
  - Los presupuestos menores a 19 bytes fallan de forma explícita con código de salida `3` y `OUTPUT_BUDGET_TOO_SMALL` por `stderr` (sin omitir el aviso JSON ni exceder el límite).
  - Documentación y sitio estático regenerados y verificados contra el ejecutable compilado.

## 0.5.1

- Actualizado al estándar **Cli-craft 0.3** (`agent-first-cli-2026`, auditoría `cli-craft audit run` en banda **Gold 8/8**):
  - Errores RFC 9457 JSON estrictamente por `stderr` (sin contaminar `stdout`) con códigos de salida semánticos (`0` éxito, `1` operacional, `2` uso, `3` validación/confirmación, `4` autenticación, `5` transitorio, `6` no encontrado).
  - Descriptores completos en `schema <comando>` (`$schema`, `output_schema`, `exit_codes`, `annotations`, `input_examples`, `next_actions`), soporte de `schema --search`/`--limit`/`--fields`/`--max-bytes`/`--format json|ndjson|toon|plain`, truncado progresivo con `size_hint`/`recovery_hint` y `planned_actions` en `--dry-run`.
  - Backend TLS de `reqwest` migrado de `aws-lc-sys` a `ring` (`rustls-no-provider` + `rustls` `ring`), eliminando la dependencia de CMake/NASM en compilaciones.
  - `LICENSE-Cli-craft` actualizado al texto canónico verbatim SPDX Apache-2.0.

## 0.5.0

- `mercadolibre` expone 75 comandos directos con opciones tipadas y ayuda individual. Por ejemplo, `mercadolibre shipment-history --shipment-id 123 --dry-run`.
- El binario y la compilación son independientes de Cli-craft. La CLI llama a las funciones locales de Rust sin iniciar un servidor. Se mantiene MCP con `serve`.
- Si venís de MCP o de la CLI 0.4, seguí la [guía de actualización](docs/AGENT_INSTALL.md). Se conservan las credenciales, el estado y los nombres anteriores. Las escrituras requieren `--confirm` o `--yes`.
- El sitio publica las opciones de cada comando, los nombres para JSON y la equivalencia con MCP.

## 0.4.0

- Mercado Libre CLI integra Cli-craft 0.1.0 en el ejecutable. Los agentes pueden buscar comandos, leer esquemas, validar argumentos y trabajar con JSON sin configurar un servidor.
- 75 operaciones accesibles desde CLI y MCP. Las 26 consultas nuevas incluyen costos y demoras de envíos, comisiones, inventario Full, visitas, reclamos, devoluciones y anunciantes.
- Entrada JSON por tubería, selección de campos, salida a archivo privado, simulación local y confirmación de escrituras en CLI.
- Guía de instalación para agentes, catálogo navegable y ejemplos para vendedores. En el ZIP de Windows el binario se llama `cli-craft-mercadolibre.exe`. El registro MCP conserva la ruta anterior.

## 0.3.3

- Auditoría de catálogo en una llamada MCP o con `catalog-audit`. Filtra por estado, título y stock, informa consultas incompletas y exporta las coincidencias a CSV en la instalación local.
- Paginación de hasta 100 IDs, consultas paralelas limitadas en lotes de 20 y selección de campos para la auditoría.
- Corrección del código de estado de `/items/bulk` para listados, reglas activas y combos.
- Las respuestas JSON no estructuradas del MCP usan formato compacto.

## 0.3.2

- Soporte nativo para **Antigravity** (app de escritorio en `~/.gemini/antigravity/mcp_config.json` y CLI `agy` en `~/.gemini/config/mcp_config.json`) junto con **Claude Code** y **Codex** en Windows 11, macOS y Linux.
- Menú interactivo de `Instalar.cmd` / `onboard` y prueba de humo de Windows 11 ampliados para cubrir los tres clientes.
- Guías para agentes y usuarios (`README.md`, `docs/AGENT_INSTALL.md`, `docs/INSTALACION.md`, `AGENTS.md`, `llms.txt`) reforzadas para usuarios no técnicos (sin abrir terminal), acceso completo desde el momento uno y actualización paso a paso sin rotar credenciales.

## 0.3.1

- Instalador para Windows 11 por usuario. El ejecutable incorpora el runtime de Visual C++ y el ZIP incluye `Instalar.cmd`.
- Instalación y diagnóstico para Claude Code y Codex. Configuración local por stdio.
- El asistente guía al vendedor para conceder todos los permisos funcionales de Mercado Libre y trabajar con acceso completo.

## 0.3.0

- Servidor y CLI en Rust con el SDK oficial de MCP. Conserva 48 herramientas, recursos, recetas, prompts, OAuth y el estado local de 0.2.x.
- El instalador actualiza entradas oficiales que usaban `uvx`, valida el arranque antes de escribir la configuración y conserva comentarios en los archivos JSONC.
- El receptor OAuth abre el puerto antes de iniciar el navegador. La renovación de tokens sigue serializada entre procesos.
- El transporte HTTP aplica la rotación del token al siguiente pedido y admite imágenes por URL HTTPS o base64. En `stdio` también admite archivos locales. Los JPG/PNG deben poder decodificarse.
- El modo solo lectura bloquea cambios en la cuenta, en las reglas del negocio y en el registro local de respuestas.
- La guía del DevCenter indica los permisos funcionales según las operaciones que necesita el vendedor.

## 0.2.0

### Instalación guiada por agentes
- `docs/AGENT_INSTALL.md`: guía única, imperativa y numerada; `AGENTS.md`, `CLAUDE.md`, `llms.txt` y el README apuntan a ella. El agente pide permiso una vez y hace todo el proceso.
- Sin clonar: `uvx --from git+https://github.com/fedeclavero/mercadolibre-mcp mercadolibre-mcp <comando>`.
- Comandos nuevos: `install` (detecta y registra en Claude Code, Claude Desktop, Codex, Gemini CLI, Cursor, Windsurf, VS Code, OpenCode, Antigravity, Cline y Zed; copia de respaldo, mezcla sin pisar, idempotente, verifica), `doctor` (diagnóstico con próximo paso), `devcenter` (valores exactos para crear la app), `mode` (lectura y escritura / solo lectura), `http-token`, `--version`.
- `setup` y `authorize` sin preguntas obligatorias: flags, variables `MELI_*` o stdin; `--json`; `authorize` captura el permiso en `https://localhost` o usa `--start`/`--finish`.
- Transporte HTTP opcional (`serve --transport http`): solo 127.0.0.1, token generado obligatorio, protección de Host/Origin. stdio sigue siendo el predeterminado.
- Modo por defecto de lectura y escritura; solo lectura opcional.

### Que las IAs usen las tools
- Instrucciones del servidor reescritas (usar las tools, no el navegador). Descripciones de todas las tools con "USÁ ESTA TOOL PARA ...".
- Tools nuevas: `meli_start_here`, `meli_find_tool`, `meli_get_recipe`, `meli_status`, `meli_my_items`, `meli_combo_plan` (lectura) y `meli_upload_picture` (sube una imagen verificada desde archivo local, base64 o URL HTTPS). Recetas también como prompts y recursos MCP.
- Los errores terminan con un "Próximo paso"; un 403 nombra el grupo de permisos del DevCenter que falta.

### Compatibilidad
- Mismos nombres y formatos de `config.json`, `token.json` y SQLite; solo se agregan campos opcionales (`mode`). Las tools existentes conservan nombre y parámetros.
