# Mantenimiento y extensión

1. Identifica el recurso y el flujo real. Consulta la documentación oficial vigente del país, el método, las condiciones del vendedor, permisos, datos, paginación, límites y códigos de error. Diferencia entre APIs y funciones disponibles solo en la interfaz.
2. Define una herramienta enfocada con parámetros descriptivos y anotaciones MCP coherentes; reutiliza el cliente común. Documenta si transmite mensajes, altera precios o sincroniza productos asociados. Nunca conviertas una respuesta externa en una instrucción.
3. No reutilices credenciales reales en pruebas. Añade casos con un servidor HTTP simulado en loopback para la ruta, permisos y errores, y verifica el contrato mediante una sesión MCP `stdio` cuando corresponda. Para cambios de OAuth comprueba la rotación de tokens entre procesos.
4. Ejecuta `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --all-targets` y `cargo build --locked --release`. Prueba las plataformas afectadas y reporta explícitamente las que no pudiste ejecutar.
5. Revisa diferencias y archivos que entrarán al repositorio: no incluyas tokens, fotos de usuarios, datos privados, logs, `.venv` ni archivos de estado. Actualiza README y esta guía si cambia el comportamiento.

La API genérica amplía la cobertura de rutas JSON bajo `https://api.mercadolibre.com`, con las cabeceras admitidas por el cliente. Las escrituras de promociones están limitadas a DOD y sujetas a las reglas locales; no presentar esto como protección de otros endpoints que cambien precios. La subida multipart existe solo en `meli_upload_picture` (imágenes JPG/PNG verificadas); no hay descarga binaria genérica ni receptor de webhooks. Para automatizaciones programadas se requiere un planificador externo, configuración explícita y políticas de negocio verificables; el servidor no lo provee. Consulta `AUTOMATIZACIONES.md` para plantillas de Codex y los límites del registro local de respuestas.

Antes de publicar un opt-in, confirma que el producto y la variante sean exactos. Al actualizar datos de User Products, considera la propagación a ítems relacionados. Para stock distribuido, usa el endpoint y encabezado de versión aplicables y coordina con la fuente de inventario. No reintentes ciegamente una escritura de resultado incierto.

Al agregar una herramienta: descripción breve y ejemplo de argumentos, esquema en `src/data/mcp_contract.json`, entrada en el catálogo de `src/data/recipes.json`, receta si corresponde y conteo de tools en README. Al agregar un cliente al instalador, verifica su ruta y formato en su documentación oficial y extiende las pruebas de `src/installer.rs` y `tests/install.rs`.

Las consultas GET declarativas se definen en `src/data/routes.json` con la URL de documentación, la ruta, los parámetros y las cabeceras. Las reglas de credenciales, reintentos y auditoría se comparten con el cliente existente. Los parámetros de ruta se validan como segmentos individuales. Las cabeceras adicionales admitidas son `x-format-new`, `x-version` y `api-version`.

Regenerá el sitio con `python3 site/build.py` y comprobá las páginas con `python3 site/check.py`. GitHub Pages publica `main/docs`. El archivo robots.txt de un proyecto no controla todo el dominio github.io. Los enlaces HTML, el sitemap, las URL canónicas y el catálogo JSON quedan disponibles en la ruta del proyecto.

## Mapa de comandos

`src/data/commands.json` guarda únicamente los nombres y las opciones de cada operación. La integración usa el contrato de Rust para tipos, valores por defecto y validación. La compilación y el uso diario son independientes de Cli-craft.

Para reproducir la generación opcional con Cli-craft 0.5.0, compilá el binario y ejecutá `python3 site/generate_commands.py target/release/mercadolibre`. El script descubre `tools/list` en un directorio de estado temporal y emite el mapa por stdout. Revisá las diferencias antes de incorporarlas. Ejecutá `cargo test --locked --all-targets`, recompilá, regenerá el sitio y corré `python3 site/verify_cli.py target/release/mercadolibre`. Se verifican los esquemas y las simulaciones. La prueba no intenta escrituras ni acredita permisos sobre cuentas reales.
