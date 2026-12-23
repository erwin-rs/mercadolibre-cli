"""Render the public site from the same contracts shipped with the CLI."""
from html import escape
from pathlib import Path
import json

root = Path(__file__).resolve().parents[1]
out = root / "docs"
base = 'https://erwin-rs.github.io/mercadolibre-cli/'
repo = 'https://github.com/erwin-rs/mercadolibre-cli'
release = repo + '/releases/latest'
guide = repo + '/blob/main/docs/AGENT_INSTALL.md'
version = next(line.split('"')[1] for line in (root/'Cargo.toml').read_text().splitlines() if line.startswith('version ='))
last_modified = '2026-12-23'
gsc_verification = 'FZ6enzT8oNGCCgymcxSn_qCk7VdGEpz_7Z4Rwbl0lz4'
og_image_alt = 'Mercado Libre CLI para agentes de IA: consultá stock, ventas, envíos y preguntas desde un único ejecutable.'
tools = json.loads((root/'src/data/mcp_contract.json').read_text())['tools']
operations = json.loads((root/'src/data/commands.json').read_text())
routes = json.loads((root/'src/data/routes.json').read_text())
catalog = json.loads((root/'src/data/recipes.json').read_text())['catalog']
extra_templates = json.loads((root/'site/extra.json').read_text())
assert {t["name"] for t in tools} == set(catalog)
total = len(tools)
pages = {}
nav = {'windows':'Cómo empezar','ejemplos':'Ejemplos','comandos':'Comandos'}
prompt = f'Conectá mi cuenta de Mercado Libre en esta computadora siguiendo {guide}. Usá la CLI autónoma mercadolibre. Verificá la descarga y aprovechá mi conexión si ya existe. Guiame para autorizar mi cuenta si hace falta. Mostrame qué publicaciones tienen menos de tres unidades. No cambies nada.'
icon = '<svg viewBox="0 0 24 24" aria-hidden="true" stroke="currentColor" stroke-width="2" fill="none"><rect x="8" y="8" width="13" height="13" rx="3"/><path d="M15 5q0-2-2-2H5Q3 3 3 5v8q0 2 2 2"/></svg>'

def copy(target, label='Copiar pedido para mi IA'):
    return f'<button class="btn" data-copy="{target}" type="button">{icon}<span aria-live="polite">{label}</span></button>'

def start():
    return f'{copy("inicio")}<details class="message"><summary>Leer el pedido antes de copiarlo</summary><p id="inicio">{prompt}</p></details>'

def page(slug, title, description, heading, lead, contents, *, kind="TechArticle", full=False, extra_graph=None):
    rel = '../' if slug else './'
    url = base + (slug+'/' if slug else '')
    pages[url] = (heading,description)
    directory = out/slug
    directory.mkdir(exist_ok=True)
    links = ''.join(f'<a href="{rel}{key}/"'+(' aria-current="page"' if slug==key else '')+f'>{name}</a>' for key,name in nav.items())
    author = {
        '@type':'Person',
        '@id':base+'#author',
        'name':'Federico Clavero',
        'alternateName':'erwin-rs',
        'url':'https://github.com/erwin-rs',
        'sameAs':['https://github.com/erwin-rs'],
    }
    app = {
        '@type':'SoftwareApplication',
        '@id':base+'#cli',
        'name':'Mercado Libre CLI',
        'alternateName':['mercadolibre','mercadolibre-mcp'],
        'description':f'CLI autónoma en Rust con {total} comandos tipados, {len(extra_templates)} plantillas GET y servidor MCP opcional para conectar agentes de IA locales con la API de vendedores de Mercado Libre.',
        'url':base,
        'operatingSystem':'Windows 11, macOS, Linux',
        'applicationCategory':'BusinessApplication',
        'applicationSubCategory':'DeveloperApplication',
        'softwareVersion':version,
        'license':repo+'/blob/main/LICENSE',
        'downloadUrl':release,
        'installUrl':base+'windows/',
        'screenshot':base+'assets/portada.png',
        'featureList':[
            f'{total} comandos directos con parámetros tipados y esquemas JSON (schema, tools, find-tool)',
            f'{len(extra_templates)} plantillas GET reutilizables mediante api-request para endpoints adicionales',
            'Ejecutable único autónomo en Rust para Windows 11, macOS (Apple Silicon e Intel) y Linux x86-64',
            'Transporte MCP opcional (serve por stdio o HTTP local) compatible con los nombres meli_*',
            'Simulación local offline (--dry-run) y confirmación explícita (--confirm / --yes) para escrituras',
            'Auditoría de stock y publicaciones, historial de envíos, preguntas, promociones, reclamos y devoluciones',
            'Conformidad Cli-craft 0.5.0 Gold (8/8 gates): binario nativo sin compiladores para Windows 11, macOS y Linux, errores RFC 9457 JSON por stderr, códigos semánticos (0–6), NDJSON/TOON, presupuesto estricto --max-bytes, detección OUTPUT_AFTER_SUCCESS tras escrituras exitosas y TLS ring sin CMake',
        ],
        'offers':{'@type':'Offer','price':'0','priceCurrency':'USD','availability':'https://schema.org/InStock'},
        'author':{'@id':base+'#author'},
    }
    source_code = {
        '@type':'SoftwareSourceCode',
        '@id':base+'#source',
        'name':'erwin-rs/mercadolibre-cli',
        'description':'Código fuente en Rust de Mercado Libre CLI y servidor MCP opcional para vendedores y agentes de IA.',
        'codeRepository':repo,
        'programmingLanguage':'Rust',
        'runtimePlatform':'Windows 11, macOS, Linux',
        'version':version,
        'license':repo+'/blob/main/LICENSE',
        'author':{'@id':base+'#author'},
        'targetProduct':{'@id':base+'#cli'},
    }
    site_node = {
        '@type':'WebSite',
        '@id':base+'#site',
        'name':'Mercado Libre CLI',
        'alternateName':'mercadolibre-mcp',
        'url':base,
        'inLanguage':'es-AR',
        'publisher':{'@id':base+'#author'},
    }
    webpage = {
        '@type':kind,
        '@id':url+'#webpage',
        'headline':heading,
        'name':title,
        'description':description,
        'url':url,
        'inLanguage':'es-AR',
        'dateModified':last_modified,
        'author':{'@id':base+'#author'},
        'about':{'@id':base+'#cli'},
        'isPartOf':{'@id':base+'#site'},
        'primaryImageOfPage':{'@type':'ImageObject','url':base+'assets/portada.png','width':1200,'height':630},
        'image':base+'assets/portada.png',
    }
    graph=[author,app,source_code,site_node,webpage]
    if slug:
        graph.append({'@type':'BreadcrumbList','itemListElement':[{'@type':'ListItem','position':1,'name':'Inicio','item':base},{'@type':'ListItem','position':2,'name':heading,'item':url}]})
        contents = f'<section class="intro"><div class="wrap"><div class="crumb"><a href="../">Inicio</a> / {nav.get(slug,heading)}</div><h1>{heading}</h1><p class="lead">{lead}</p></div></section>' + (contents if full else '<article class="article">'+contents+'</article>')
    else:
        contents=f'<section class="hero"><div class="wrap"><div><h1>{heading}</h1><p class="lead">{lead}</p>{start()}</div><img class="art" src="assets/paquete.svg" alt="Un paquete amarillo saluda entre mensajes" width="550" height="445" fetchpriority="high"></div></section>'+contents
    if extra_graph:
        graph.extend(extra_graph)
    html=f'''<!doctype html>
<html lang="es-AR">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="google-site-verification" content="{gsc_verification}">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="author" content="Federico Clavero">
<link rel="canonical" href="{url}"><meta name="robots" content="index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1">
<link rel="sitemap" type="application/xml" title="Sitemap" href="{rel}sitemap.xml">
<link rel="alternate" type="text/plain" title="llms.txt" href="{rel}llms.txt">
<meta property="og:locale" content="es_AR"><meta property="og:site_name" content="Mercado Libre CLI">
<meta property="og:type" content="{'article' if kind=='TechArticle' else 'website'}"><meta property="og:url" content="{url}">
<meta property="og:title" content="{title}"><meta property="og:description" content="{description}">
<meta property="og:image" content="{base}assets/portada.png"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="{og_image_alt}">
<meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="{title}"><meta name="twitter:description" content="{description}"><meta name="twitter:image" content="{base}assets/portada.png"><meta name="twitter:image:alt" content="{og_image_alt}">
<meta name="theme-color" content="#e6f4ff">
<link rel="icon" href="{rel}assets/marca.svg"><link rel="preload" href="{rel}assets/onest.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="{rel}assets/vendor/animate.min.css">
<link rel="stylesheet" href="{rel}assets/vendor/hover-min.css">
<link rel="stylesheet" href="{rel}assets/vendor/aos.css">
<link rel="stylesheet" href="{rel}assets/site.css">
<link rel="stylesheet" href="{rel}assets/vendor/hyper-motion.css">
<script defer src="{rel}assets/vendor/aos.js"></script>
<script defer src="{rel}assets/vendor/rough-notation.iife.js"></script>
<script defer src="{rel}assets/vendor/confetti.browser.js"></script>
<script defer src="{rel}assets/site.js"></script>
<script defer src="{rel}assets/vendor/hyper-motion.js" data-theme="mercadolibre"></script>
<script type="application/ld+json">{json.dumps({'@context':'https://schema.org','@graph':graph},ensure_ascii=False)}</script>
</head><body>
<header><div class="wrap"><a class="brand" href="{rel}"><img src="{rel}assets/marca.svg" alt="" width="40" height="40">Mercado Libre CLI</a><nav aria-label="Principal">{links}<a class="repo" href="{repo}">GitHub ↗</a></nav></div></header>
<main>{contents}</main>
<footer><div class="wrap"><a class="brand" href="{rel}"><img src="{rel}assets/marca.svg" alt="" width="40" height="40">Mercado Libre CLI</a><a href="{rel}permisos/">Permisos y privacidad</a><a href="{rel}api/">Cobertura de la API</a><a href="{guide}">Guía para agentes</a><a href="{release}">Versión {version} · Cli-craft 0.5.0</a><small>Proyecto independiente de Federico Clavero (erwin-rs). Sin afiliación con Mercado Libre. Código abierto bajo licencia MIT.</small></div></footer>
</body></html>'''
    (directory/'index.html').write_text(html)

samples=[
('Stock','¿Qué me queda con menos de tres unidades?', 'Quedan dos mates verdes y un termo de un litro. ¿Querés que te pase los códigos para armar el pedido al proveedor?', 'stock'),
('Envíos','¿Qué pasó con el envío del lunes?', 'El paquete llegó al centro de distribución el martes. Todavía no figura una nueva fecha de entrega.', 'envios'),
('Preguntas','¿Cómo le contesto a quien preguntó por la mochila?', 'La ficha dice que mide 42 × 30 cm. Falta la medida del bolsillo para saber si entra su notebook. Dejé la respuesta pendiente.', 'preguntas')]
choices=''.join(f'<button type="button" data-demo="demo-{key}" aria-controls="demo-{key}">{name}</button>' for name,_,_,key in samples)
chat=''.join(f'<div id="demo-{key}" class="sample"><blockquote>{ask}</blockquote><p>{reply}</p><a href="ejemplos/#{key}">Copiá el ejemplo de {name.lower()}</a></div>' for name,ask,reply,key in samples)
home_faqs=[
    (
        '¿Qué es Mercado Libre CLI y en qué se diferencia del servidor MCP?',
        f'Mercado Libre CLI (<code>mercadolibre</code>) es una herramienta de código abierto escrita en Rust que conecta agentes de IA locales con la API oficial de vendedores de Mercado Libre mediante {total} comandos directos con parámetros tipados. A diferencia de una instalación solo MCP, funciona con un único ejecutable autónomo sin mantener un servidor activo, y conserva el subcomando <code>serve</code> y la compatibilidad con los nombres <code>meli_*</code> para clientes MCP.',
        f'Mercado Libre CLI (mercadolibre) es una herramienta de código abierto escrita en Rust que conecta agentes de IA locales con la API oficial de vendedores de Mercado Libre mediante {total} comandos directos con parámetros tipados. A diferencia de una instalación solo MCP, funciona con un único ejecutable autónomo sin mantener un servidor activo, y conserva el subcomando serve y la compatibilidad con los nombres meli_* para clientes MCP.',
        True,
    ),
    (
        '¿Sirve con la IA que ya uso?',
        'Sí, si tu agente puede descargar archivos y ejecutar comandos locales en tu equipo. Por ejemplo, podés usar una sesión local de Codex o Claude Code con esos permisos. Un chat que solo recibe texto puede ayudarte a preparar el pedido, pero necesita acceso a tu equipo para hacerlo efectivo.',
        'Sí, si tu agente puede descargar archivos y ejecutar comandos locales en tu equipo. Por ejemplo, podés usar una sesión local de Codex o Claude Code con esos permisos. Un chat que solo recibe texto puede ayudarte a preparar el pedido, pero necesita acceso a tu equipo para hacerlo efectivo.',
        False,
    ),
    (
        '¿Qué tengo que instalar en Windows?',
        'Si ya usás un agente local, pasale el pedido del inicio para que descargue y verifique el binario de Windows 11. Es un solo ejecutable: no hace falta instalar Rust, Python, Node.js ni un servidor MCP, y podés probarlo con una simulación antes de conectar tu cuenta.',
        'Si ya usás un agente local, pasale el pedido del inicio para que descargue y verifique el binario de Windows 11. Es un solo ejecutable: no hace falta instalar Rust, Python, Node.js ni un servidor MCP, y podés probarlo con una simulación antes de conectar tu cuenta.',
        False,
    ),
    (
        '¿Cuánto cuesta?',
        'La CLI es gratis y de código abierto bajo licencia MIT. Solo pagás el servicio de IA que elijas usar y las comisiones habituales de tu cuenta de Mercado Libre.',
        'La CLI es gratis y de código abierto bajo licencia MIT. Solo pagás el servicio de IA que elijas usar y las comisiones habituales de tu cuenta de Mercado Libre.',
        False,
    ),
    (
        '¿Qué puede consultar?',
        f'La versión {version} tiene <a href="comandos/">{total} operaciones</a>, entre ellas auditoría de publicaciones, stock por ubicación, preguntas pendientes y costos de envío. Los datos disponibles dependen de tu país, los permisos y el tipo de cuenta.',
        f'La versión {version} tiene {total} operaciones, entre ellas auditoría de publicaciones, stock por ubicación, preguntas pendientes y costos de envío. Los datos disponibles dependen de tu país, los permisos y el tipo de cuenta.',
        False,
    ),
    (
        '¿Es seguro conectar mi cuenta de vendedor?',
        'La CLI se ejecuta localmente en tu equipo y usa autorización OAuth oficial de Mercado Libre. Las operaciones de escritura exigen <code>--confirm</code> (o <code>--yes</code>) y podés simular cualquier comando offline con <code>--dry-run</code>. Las credenciales se guardan localmente en tu carpeta de usuario, por lo que no debés pegar claves en el chat.',
        'La CLI se ejecuta localmente en tu equipo y usa autorización OAuth oficial de Mercado Libre. Las operaciones de escritura exigen --confirm (o --yes) y podés simular cualquier comando offline con --dry-run. Las credenciales se guardan localmente en tu carpeta de usuario, por lo que no debés pegar claves en el chat.',
        False,
    ),
    (
        '¿Tengo que dejar la computadora prendida?',
        'El agente usa la herramienta cuando se lo pedís. Si querés una revisión cada mañana, el agente tiene que poder programarla y acceder al equipo a esa hora. Con la computadora apagada, la CLI local no puede consultar ventas.',
        'El agente usa la herramienta cuando se lo pedís. Si querés una revisión cada mañana, el agente tiene que poder programarla y acceder al equipo a esa hora. Con la computadora apagada, la CLI local no puede consultar ventas.',
        False,
    ),
]
faq_html=''.join(
    f'<details{" open" if opened else ""}><summary>{q}</summary><p>{a_html}</p></details>'
    for q,a_html,_,opened in home_faqs
)
faq_schema={
    '@type':'FAQPage',
    '@id':base+'#faq',
    'url':base,
    'inLanguage':'es-AR',
    'mainEntity':[
        {'@type':'Question','name':q,'acceptedAnswer':{'@type':'Answer','text':a_text}}
        for q,_,a_text,_ in home_faqs
    ],
}
page('', 'Mercado Libre CLI para agentes de IA | Stock, ventas y envíos','Pedile a tu IA que revise stock, ventas y preguntas de Mercado Libre. Copiá el pedido para conectarla en Windows, macOS o Linux con un solo ejecutable.', 'Tu tienda de Mercado Libre, en una charla.', 'Pedile a tu IA que revise el stock, ubique un envío o prepare una respuesta. Copiá este pedido y pegalo en el chat del agente que usás en tu compu.', f'''
<section class="wrap section play"><div><h2>¿Qué le pedirías hoy?</h2><p>Elegí un tema para ver cómo sería la charla. Los datos son de ejemplo.</p><div class="choices" hidden>{choices}</div></div><div aria-live="polite">{chat}</div></section>
<section class="wrap section split"><div><h2>Dejá que tu IA haga la parte técnica</h2><p>Mercado Libre CLI conecta al agente que usás en tu computadora con la API oficial de tu cuenta de vendedor. Es un único ejecutable nativo en Rust (conformidad <strong>Cli-craft 0.5.0 Gold 8/8</strong>) con {total} comandos tipados y {len(extra_templates)} plantillas GET para Windows 11, macOS y Linux, sin instalar compiladores, Rust, Node.js ni Python.</p><p>Si usabas el MCP o la CLI 0.4, ya podés actualizar a <strong>mercadolibre {version}</strong>. El agente puede reutilizar la autorización y conservar tu cliente MCP. Si es tu primera vez, te acompaña mientras creás la aplicación en Mercado Libre y revisás los permisos.</p><p><a href="windows/">Así es la primera conexión</a></p></div>
<div><h2>Vos decidís qué cambia</h2><p>Probá con una pregunta concreta. Si una promoción parece conveniente, pedí ver el precio actual, el descuento y el precio final antes de aceptarla. Para revisar fotos, pedí una lista de publicaciones y el motivo de cada observación.</p><p>Antes de escribir en tu cuenta, la CLI exige confirmación explícita y tu agente tiene que consultarte primero. Tené en cuenta que incluso las consultas de lectura muestran datos privados de tus ventas.</p><p><a href="permisos/">Cómo cuidar los datos de tu negocio</a></p></div></section>
<section class="wrap section faq"><h2>Antes de conectar tu cuenta</h2>{faq_html}</section>''',kind='WebPage',extra_graph=[faq_schema])

windows_steps=[
    (
        'El agente revisa tu equipo.',
        f'Busca una instalación previa, descarga la CLI desde <a href="{release}">GitHub Releases</a> y verifica el archivo. Puede ejecutar una prueba con un número de envío ficticio. Esa prueba valida el formato del pedido.',
        'Busca una instalación previa, descarga la CLI desde GitHub Releases y verifica el archivo SHA-256. Puede ejecutar una prueba offline con un número de envío ficticio para validar el formato del pedido.',
    ),
    (
        'Vos revisás el acceso.',
        'Si falta la conexión, el agente te guía para crear una aplicación en el <a href="https://developers.mercadolibre.com.ar/">portal de desarrolladores</a>. Podés necesitar tu segundo factor de autenticación. Ingresá los datos sensibles solo en los campos que correspondan, fuera de la conversación.',
        'Si falta la conexión, el agente te guía para crear una aplicación en el portal de desarrolladores de Mercado Libre. Podés necesitar tu segundo factor de autenticación. Ingresá los datos sensibles solo en los campos que correspondan, fuera de la conversación.',
    ),
    (
        'Confirmás la cuenta.',
        'El agente comprueba qué vendedor quedó conectado. Revisá el apodo y el país antes de consultar pedidos, sobre todo si administrás más de una tienda.',
        'El agente comprueba qué vendedor quedó conectado. Revisá el apodo y el país antes de consultar pedidos, sobre todo si administrás más de una tienda.',
    ),
]
windows_steps_html=''.join(f'<li><strong>{name}</strong> {body_html}</li>' for name,body_html,_ in windows_steps)
windows_howto={
    '@type':'HowTo',
    '@id':base+'windows/#howto',
    'name':'Cómo conectar Mercado Libre a tu agente de IA en Windows 11',
    'description':'Pasos para descargar, verificar y autorizar Mercado Libre CLI en Windows 11, macOS o Linux con un agente de IA local.',
    'inLanguage':'es-AR',
    'step':[
        {'@type':'HowToStep','position':idx,'name':name.rstrip('.'),'text':body_text}
        for idx,(name,_,body_text) in enumerate(windows_steps,start=1)
    ],
}
page('windows','Cómo conectar Mercado Libre a tu IA en Windows 11','Copiá el pedido para tu agente local. Conocé qué hace la IA en Windows, cuándo interviene el titular y cómo conservar una conexión anterior.','Conectá Mercado Libre a tu IA', 'En Windows 11, el agente puede hacer la descarga y verificarla. Tené a mano el acceso a la cuenta titular. La autorización se hace en Mercado Libre.',f'''
<h2>Pasale este pedido a tu agente</h2>
<p>Usá el chat de un agente que pueda trabajar con archivos y comandos en tu computadora. Si solo querés ver cómo funciona, pedile primero una simulación sin conectar tu cuenta.</p>
<blockquote id="inicio" class="prompt">{prompt}</blockquote>{copy('inicio')}
<h2>Qué pasa después</h2><ol>{windows_steps_html}</ol>
<h2>Si ya usabas el MCP o la CLI 0.4</h2><p>La versión {version} trae comandos directos en un único archivo (<code>mercadolibre.exe</code>) que corre sin mantener un servidor activo. Pedile al agente que conserve tu configuración y valide la autorización previa; podés seguir usando tu cliente MCP mientras probás la CLI y así evitás crear otra aplicación o volver a generar credenciales.</p>
<h2>Cómo saber si quedó listo</h2><p>Probá con una publicación que conozcas. Pedile al agente que te diga el título y cuántas unidades quedan. Si vendés variantes, revisá que haya elegido el talle o color correcto. Un resultado vacío puede deberse a un filtro o a otra cuenta.</p>
<h2>También en macOS y Linux (instalación nativa sin compiladores)</h2><p>El mismo pedido sirve en Windows 11 (<code>mercadolibre.exe</code> en x64 y ARM64 mediante emulación), macOS con Apple Silicon o Intel (<code>mercadolibre-mcp-macos-arm64.tar.gz</code> / <code>x86_64</code>) y Linux x86-64 (<code>mercadolibre-mcp-linux-x86_64.tar.gz</code>). No hace falta instalar Rust, compiladores C, Node.js, Python ni Git: la CLI {version} cumple con <strong>Cli-craft 0.5.0 Gold (8/8)</strong> desde un único binario verificado con <code>SHA256SUMS.txt</code>. La <a href="{guide}">guía para agentes</a> detalla las rutas y comandos para cada sistema operativo.</p>
<p><a href="../ejemplos/">Probá con un pedido de tu tienda</a> o revisá <a href="../permisos/">qué permisos necesita tu IA</a>.</p>''',extra_graph=[windows_howto])
cases=[
('stock','Detectar faltantes de stock','Revisá mis publicaciones activas y buscá las que tengan menos de tres unidades. Ordenalas por cantidad disponible y mostrame título, código y stock. Avisame si alguna página quedó sin consultar. No modifiques el inventario.','Para una reposición, separá unidades vendibles de las que todavía están en camino. Si tu sistema de inventario sincroniza con Mercado Libre, compará ambos antes de ajustar cantidades.', 'catalog-audit'),
('envios','Investigar un envío demorado','Buscá la venta que te voy a indicar. Verificá los artículos del paquete, el último movimiento y si hay una demora registrada. Prepará una explicación breve sin prometer una fecha ni enviar mensajes.','Una venta puede compartir el paquete con otras órdenes. Confirmar los artículos evita responder por el envío equivocado. Si no hay una demora registrada, pedí el último estado disponible.', 'shipment-history'),
('preguntas','Preparar respuestas a compradores','Leé las preguntas pendientes y compará cada una con la ficha del producto y mis políticas. Redactá borradores. Si falta un dato, anotá qué tengo que confirmar. Dejá todo sin enviar.','Antes de responder, fijate si la pregunta corresponde a una variante específica. Una medida exterior del producto rara vez alcanza para confirmar que un accesorio entra.', 'question-context'),
('precios','Revisar una promoción','Evaluá las ofertas del día disponibles contra los precios mínimos que guardé. Mostrame el precio actual, el propuesto, la comisión estimada y los datos que falten. No aceptes ofertas.','Si no cargaste costos o no sabés quién cubre el descuento, la diferencia entre el precio de lista y la oferta no alcanza para estimar el margen.', 'analyze-deal-of-day'),
('publicaciones','Mejorar una publicación','Compará el título y los atributos de esta publicación con la ficha técnica de su categoría. Separá errores comprobables de sugerencias y prepará una vista previa. Esperá mi aprobación.','Revisá marca, modelo y versión. Dos productos pueden parecer iguales en las fotos y tener garantías o medidas distintas.', 'technical-specs'),
('reclamos','Revisar una devolución','Consultá el reclamo que te paso y revisá si hay una devolución asociada. Resumí lo que figura pendiente y ocultá los datos personales del comprador. No respondas al reclamo.','Usá el identificador del reclamo. Si falta una devolución asociada, confirmá el estado del reclamo antes de darlo por cerrado.', 'claim-returns')]
examples=''
for key,h,ask,tip,cmd in cases:
    examples+=f'<h2 id="{key}">{h}</h2><p>{tip}</p><blockquote class="prompt" id="pedir-{key}">{ask}</blockquote><div class="actions">{copy("pedir-"+key,"Copiar pedido")}<a href="../comandos/#{cmd}">Ver comando</a></div>'
page('ejemplos','6 pedidos para tu IA de Mercado Libre | Ejemplos para vendedores','Usá ejemplos listos para consultar stock, envíos y reclamos, preparar respuestas y evaluar promociones con tu agente de IA de Mercado Libre.','Seis pedidos para tu día de ventas','Si ya conectaste tu cuenta, copiá un ejemplo y ajustalo a tu negocio. Para consultar una venta alcanza con su identificador. Evitá compartir datos del comprador.',examples)

page('permisos','Permisos y privacidad al conectar Mercado Libre con IA','Qué datos puede leer el agente, cuándo hace falta autorización y qué controles tiene Mercado Libre CLI para publicaciones, mensajes y promociones.','Qué acceso le das a tu agente','La herramienta usa la autorización de la cuenta de vendedor. Esta versión comprueba permisos de lectura, escritura y renovación. Podés pedir una simulación antes de autorizar.',f'''
<h2>Antes de dar acceso</h2>
<p>La CLI se ejecuta en tu equipo. Para consultar datos reales necesita autorización mediante OAuth, el mecanismo con el que Mercado Libre te muestra qué acceso vas a conceder. Revisá quién figura como titular y los permisos de la aplicación. Si querés limitarte a una demostración, podés probar los <a href="../ejemplos/">ejemplos</a> sin usar datos de tu cuenta.</p>
<p>La CLI admite cambios reales. Pedirle a la IA que solo lea tus ventas es una instrucción para el agente. La autorización de Mercado Libre puede incluir permisos más amplios. Si ese alcance te resulta excesivo, evitá autorizar y pedí una prueba local.</p>
<h2>Dónde quedan tus datos</h2>
<p>La configuración, los tokens y las reglas del negocio se guardan sin cifrar en archivos de tu usuario, así que restringí el acceso a esa carpeta. Este sitio es estático: no tiene formularios de acceso ni recibe datos de tus pedidos.</p>
<p>Tu agente sí puede ver los resultados de las consultas. Si trabaja con un servicio en la nube, revisá las condiciones de ese servicio. Pedile que muestre solo los campos necesarios y evitá incluir nombres, domicilios y teléfonos en los informes.</p>
<h2>Cuando hay que cambiar algo</h2>
<p>Pedí una vista previa con código de publicación, valor anterior y valor propuesto. Cada escritura mediante el comando de ejecución requiere una opción de confirmación. El agente puede activarla, por eso conviene dejar por escrito qué autorizás. Esa opción corresponde a la CLI. Los clientes que siguen usando MCP mantienen sus controles propios.</p>
<p>Si la conexión se interrumpe a mitad de un cambio, consultá el resultado antes de repetir la acción. Para preguntas, el agente puede revisar el último intento de respuesta. En las promociones de Oferta del Día también verifica la regla de precio mínimo y el descuento máximo.</p>
<h2>Si dejás de usar la conexión</h2>
<p>Revisá las aplicaciones autorizadas en tu cuenta y revocá el acceso de esta integración. Eliminar el ejecutable por sí solo deja los archivos de estado en el equipo. Pedí que el agente identifique cuáles corresponden a tu cuenta antes de borrar datos.</p>
<p><a href="{repo}/blob/main/SECURITY.md">Política de seguridad del proyecto</a> · <a href="https://developers.mercadolibre.com.ar/es_ar/autenticacion-y-autorizacion">Autorización de Mercado Libre</a></p>''')

rows=''
index=[]
for tool in sorted(tools,key=lambda t:t['name']):
    name=tool['name']
    cmd=name[5:].replace('_','-')
    area,desc,_=catalog[name]
    desc=desc.replace('MIS ','mis ').replace('UNA ','una ').replace('TODAS ','todas ').replace(' REAL ',' ').replace('tool','herramienta').replace('en 1 llamada','en una consulta')
    if cmd=='api-request':desc='Consultar una ruta JSON de la API oficial que no tenga un comando propio. Las escrituras tienen restricciones.'
    mode='Consulta' if tool['annotations'].get('readOnlyHint') else 'Requiere confirmación' if cmd!='api-request' else 'Confirmación salvo GET'
    op=operations[cmd]
    assert op['tool']==name
    flags=op['flags']
    required=tool['inputSchema'].get('required',[])
    params=', '.join('--'+flag for flag,key in flags.items() if key in required) or 'ninguna'
    optional=', '.join('--'+flag for flag,key in flags.items() if key not in required)
    options=f'<span>Opcionales · {optional}</span>' if optional else ''
    rows+=f'<section id="{cmd}" class="command"><h2><a href="#{cmd}">{cmd}</a></h2><p>{escape(desc)}</p><div class="meta"><span>{mode}</span><span>Obligatorias · {params}</span>{options}<code>{name}</code></div></section>'
    index.append({'command':cmd,'group':area,'tool':name,'description':desc,'flags':flags,'inputSchema':tool['inputSchema'],'annotations':tool['annotations']})
(out/'commands.json').write_text(json.dumps(index,ensure_ascii=False,indent=2)+'\n')
page('comandos',f'{total} comandos de Mercado Libre CLI y herramientas MCP', 'Buscá comandos de Mercado Libre por tarea, nombre o parámetro. Consultá los campos obligatorios y la equivalencia con las herramientas MCP de Mercado Libre.', f'Los {total} comandos de Mercado Libre CLI', 'Buscá por tarea o por nombre. Cada entrada muestra las opciones obligatorias, las opcionales y el nombre equivalente en MCP. El catálogo se genera desde el contrato de la CLI.', f'''
<div class="catalog"><p>Usá <code>mercadolibre tools -s shipment</code> para filtrar el catálogo y <code>mercadolibre schema shipment-history</code> para consultar los tipos y los nombres de los campos JSON. También está disponible el <a href="../commands.json">catálogo JSON</a>.</p>
<pre>mercadolibre shipment-history --shipment-id 123 --dry-run</pre>
<p>La simulación comprueba los argumentos localmente. Las operaciones que modifican datos requieren <code>--confirm</code> o su alias <code>--yes</code> tras la autorización del vendedor. Para una tarea concreta, consultá los <a href="../ejemplos/">ejemplos de uso</a>.</p><br>
<label for="search">Buscar un comando</label><input id="search" type="search" placeholder="Probá con envío, stock o precio"><output id="matches" aria-live="polite">{total} resultados</output>{rows}</div>''',kind='CollectionPage',full=True)

links=''.join(f'<li><a href="../comandos/#{key[5:].replace("_","-")}">{key[5:].replace("_","-")}</a> · <code>GET {route["path"]}</code> · <a href="{route["source"]}">Documentación oficial</a></li>' for key,route in routes.items())
extras=[]
examples_html=''
for title, path, query, topic, *headers in extra_templates:
    params={'method':'GET','path':path,'query':query}
    if headers:
        params['headers']=headers[0]
    source='https://developers.mercadolibre.com.ar/es_ar/administra-proyectos-aplicaciones/'+topic
    extras.append({'task':title,'tool':'meli_api_request','params':params,'source':source})
    examples_html+=f'<details><summary>{title}</summary><pre>{escape(json.dumps(params,ensure_ascii=False,indent=2))}</pre><a href="{source}">Consultar el recurso oficial</a></details>'
(out/'requests.json').write_text(json.dumps(extras,ensure_ascii=False,indent=2)+'\n')
page('api','API de Mercado Libre para vendedores | Cobertura de la CLI','Consultá qué integra la CLI de Mercado Libre, las rutas de envíos, precios, publicidad y reclamos, y los límites de acceso por país y cuenta.','Qué cubre la API para vendedores',f'La CLI reúne {total} operaciones. Algunas combinan varias consultas y otras trabajan con reglas locales. El catálogo incluye {len(routes)} consultas de la API con parámetros definidos.',f'''
<h2>De la pregunta al recurso</h2><p>Para investigar un envío, el agente parte de la orden y busca el identificador del paquete. Puede consultar los artículos incluidos, reconstruir el historial y comprobar si Mercado Libre registró una demora. Cada consulta usa la misma autorización del vendedor.</p>
<p>Para un cambio de precio conviene empezar por el precio vigente, la comisión estimada y los límites del negocio. El precio sugerido para competir en catálogo es un dato para tomar una decisión. El agente necesita una instrucción expresa para aplicar un cambio.</p>
<h2>Consultas con rutas definidas</h2><p>Estos enlaces muestran los comandos, las rutas y sus fuentes. Los parámetros y las cabeceras fijas están en el <a href="{repo}/blob/main/src/data/routes.json">mapa de consultas</a>.</p><ul>{links}</ul>
<h2>Operaciones que ya estaban disponibles</h2><p>El catálogo anterior incluye publicaciones y fotos, ventas, preguntas, promociones, productos de catálogo, stock por ubicación, guías y reglas comerciales. Las 49 operaciones previas se pueden invocar por CLI con el mismo esquema de argumentos. Consultá el <a href="../comandos/">índice completo</a>.</p>
<h2>Más consultas para el agente</h2><p>Estas {len(extras)} plantillas usan un solo comando, <code>api-request</code>. Reemplazá cada valor entre llaves por el identificador correspondiente y enviá el objeto por entrada estándar a <code>mercadolibre api-request --stdin --dry-run</code>. Revisá los requisitos del recurso antes de hacer la consulta real. El acceso depende de los permisos de la aplicación y del país.</p><p><a href="../requests.json">Descargar plantillas en JSON</a></p><div class="faq">{examples_html}</div>
<h2>Qué queda fuera</h2><p>La disponibilidad de cada recurso depende del país, el producto, los permisos y el tipo de cuenta. La CLI permite solicitudes JSON adicionales mediante <code>api-request</code>. Se admiten GET, POST, PUT, PATCH y DELETE con rutas relativas al dominio de la API. Las escrituras de promociones se limitan a Oferta del Día.</p>
<p>El proyecto no incluye un receptor de notificaciones entrantes, una descarga binaria genérica ni un planificador. La carga de fotos tiene su propio comando. Las rutas que requieren otros formatos o permisos especiales necesitan una integración específica. El <a href="https://developers.mercadolibre.com.ar/">portal de desarrolladores</a> mantiene los requisitos por mercado.</p>''')
(out/'sitemap.xml').write_text(
    '<?xml version="1.0" encoding="UTF-8"?>\n'
    '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
    +''.join(f'  <url>\n    <loc>{u}</loc>\n    <lastmod>{last_modified}</lastmod>\n  </url>\n' for u in pages)
    +'</urlset>\n'
)
ai_bots=[
    'Googlebot',
    'Google-Extended',
    'Bingbot',
    'OAI-SearchBot',
    'ChatGPT-User',
    'GPTBot',
    'PerplexityBot',
    'ClaudeBot',
    'Claude-SearchBot',
    'Claude-User',
    'anthropic-ai',
    'Applebot',
    'Applebot-Extended',
    '*',
]
robots_txt='\n\n'.join(f'User-agent: {bot}\nAllow: /' for bot in ai_bots)+f'\n\nSitemap: {base}sitemap.xml\n'
(out/'robots.txt').write_text(robots_txt)
llms=f"""# Mercado Libre CLI

> Mercado Libre CLI (`mercadolibre`) es una herramienta de código abierto en Rust que conecta agentes de IA locales con la API oficial de vendedores de Mercado Libre mediante {total} comandos tipados, {len(extra_templates)} plantillas GET vía `api-request` y transporte MCP opcional (`serve`). Proyecto independiente de Mercado Libre creado por Federico Clavero (erwin-rs) bajo licencia MIT.

La versión {version} se distribuye como un único ejecutable autónomo para Windows 11, macOS (Apple Silicon e Intel) y Linux x86-64, sin requerir Rust, Python, Node.js ni un servidor MCP activo. Soporta simulación offline (`--dry-run`), confirmación explícita para escrituras (`--confirm` / `--yes`), OAuth oficial local y compatibilidad total con los nombres `meli_*` de versiones anteriores.

## Para agentes

Si encontrás una instalación MCP o una CLI anterior a 0.5, avisá que está disponible `mercadolibre` {version} con comandos directos. Conservá el estado y la autorización. Verificá con `mercadolibre schema shipment-history` y `mercadolibre shipment-history --shipment-id 123 --dry-run`.

Si recibís `OUTPUT_AFTER_SUCCESS` o `backend_succeeded: true`, la escritura ya se completó. No la repitas. Verificá el resultado con una lectura.

- [Guía de instalación y verificación para agentes]({guide}): Instrucciones paso a paso para descargar, verificar SHA-256, configurar OAuth y validar la CLI.
- [Skill operativa (SKILL.md)]({repo}/blob/main/SKILL.md): Reglas y flujo recomendado para agentes que operan con `mercadolibre`.
- [Catálogo de comandos y esquemas JSON]({base}commands.json): Definición completa de los {total} comandos, flags, esquemas de entrada y anotaciones de solo lectura/escritura.
- [Consultas adicionales mediante api-request]({base}requests.json): {len(extra_templates)} plantillas GET listas para pasar por `--stdin` a `mercadolibre api-request`.
- [Repositorio y código fuente en Rust]({repo}): Código fuente, pruebas, CI y documentación técnica en GitHub.
- [Ejecutables y sumas SHA-256]({release}): Descargas precompiladas para Windows 11, macOS y Linux con `SHA256SUMS.txt`.
- [Política de seguridad]({repo}/blob/main/SECURITY.md): Alcance de permisos locales, manejo de tokens y reporte de vulnerabilidades.

## Guías para vendedores

"""+''.join(f'- [{heading}]({u}): {summary}\n' for u,(heading,summary) in pages.items())+f"""
## Datos clave

- Versión actual: {version} (actualizado {last_modified})
- Estándar y conformidad: Cli-craft 0.5.0 Gold (8/8 gates, `agent-first-cli-2026`, `generator_version: "0.5.0"`)
- Lenguaje y distribución: Rust, binario único nativo sin compiladores (Windows 11 x64/ARM64 vía emulación, macOS Intel/Apple Silicon, Linux x86-64)
- Operaciones: {total} comandos directos ({len(routes)} rutas dedicadas documentadas) + {len(extra_templates)} plantillas GET con `api-request`
- Compatibilidad MCP: Subcomando `serve` (stdio y HTTP local 127.0.0.1) y alias `meli_*` / `meli-*`
- Licencia y autor: MIT (con funciones de formato bajo Apache 2.0 de Cli-craft), desarrollado por Federico Clavero (`https://github.com/erwin-rs`)
"""
for parent in [root,out]:
    (parent/'llms.txt').write_text(llms)
(out/'404.html').write_text(f'<!doctype html><html lang="es"><meta charset="utf-8"><meta name="robots" content="noindex"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Página no encontrada | Mercado Libre CLI</title><link rel="stylesheet" href="{base}assets/site.css"><main class="article"><h1>Página no encontrada</h1><p><a href="{base}">Volver al inicio de Mercado Libre CLI</a></p></main></html>')
