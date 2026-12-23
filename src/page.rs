//! Plantilla HTML. Todo texto de `content` pasa por `esc`.
//!
//! El único script es `/mapa.js` (zoom y municipios del mapa); la CSP no admite otro. Tampoco hay
//! atributos `style` en línea: todo el diseño vive en `assets/styles.css`.

use crate::content::{HANDLE, INTRO, NAME, PLACE, SOCIAL};
use crate::departamentos::{DEPARTAMENTOS, VIEW_H, VIEW_W};

const DESCRIPTION: &str =
    "Jhan Castrellón: análisis de datos, riesgo territorial e investigación en Colombia. \
Relieve sombreado de las tres cordilleras y la Sierra Nevada de Santa Marta.";

/// Versión de la hoja de estilos: súbela al cambiar `assets/styles.css` para saltar la caché.
const CSS_V: u32 = 33;

/// Escapa los caracteres con significado en HTML.
pub fn esc(s: &str) -> String {
    s.chars()
        .fold(String::with_capacity(s.len()), |mut out, c| {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#39;"),
                _ => out.push(c),
            }
            out
        })
}

fn head(title: &str, mapa: bool) -> String {
    let mapa_css = if mapa {
        "<link rel=\"stylesheet\" href=\"/mapa/maplibre-gl.css?v=6.23.1\">\n"
    } else {
        ""
    };
    format!(
        r##"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>{title}</title>
<meta name="description" content="{desc}">
<meta name="color-scheme" content="light dark">
<meta name="author" content="{name}">
<meta property="og:type" content="website">
<meta property="og:locale" content="es_CO">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta name="twitter:card" content="summary">
<meta name="twitter:creator" content="{handle}">
<meta name="theme-color" content="#f2f2ee" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#0b0c0b" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preload" href="/fuentes/google-sans-flex.woff2" as="font" type="font/woff2" crossorigin>
{mapa_css}<link rel="stylesheet" href="/styles.css?v={CSS_V}">
</head>"##,
        title = esc(title),
        desc = esc(DESCRIPTION),
        name = esc(NAME),
        handle = esc(HANDLE),
    )
}

/// Sobre de correo: el botón «Escríbeme» es solo este ícono, con su nombre para lectores de pantalla.
/// Va primero en la fila de redes, encima del pie.
const MAIL_LI: &str = r#"<li><a class="red correo" href="/correo" title="Escríbeme"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5.5" width="18" height="13" rx="2.6"/><path d="m4 7.4 8 6 8-6"/></svg><span class="oculto">Escríbeme</span></a></li>"#;
/// Logo: cóndor andino planeando, visto desde arriba (ver `crate::condor`).
fn mark() -> String {
    format!(
        r#"<svg class="condor" viewBox="{vb}" aria-hidden="true"><path class="condor-negro" d="{ink}"/><path class="condor-blanco" d="{white}"/></svg>"#,
        vb = crate::condor::VIEW_BOX,
        ink = crate::condor::PLUMAJE,
        white = crate::condor::BLANCO,
    )
}
const PIN: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 21.2s-6.3-5.4-6.3-10.6a6.3 6.3 0 0 1 12.6 0c0 5.2-6.3 10.6-6.3 10.6Z"/><circle cx="12" cy="10.4" r="2.2"/></svg>"#;
const OPEN_TAB: &str = r#"<span class="oculto"> (se abre en una pestaña nueva)</span>"#;

fn bar() -> String {
    format!(
        r##"<a class="saltar" href="#acerca">Saltar al contenido</a>
<header class="barra">
  <a class="marca" href="#inicio" aria-label="{name}: inicio">{mark}<span>{name}</span></a>
</header>"##,
        name = esc(NAME),
        mark = mark(),
    )
}

fn socials() -> String {
    SOCIAL
        .iter()
        .map(|s| {
            format!(
                r#"<li><a class="red" href="{url}" rel="me noopener noreferrer" target="_blank"><svg viewBox="0 0 24 24" aria-hidden="true">{icon}</svg><span class="oculto">{name}</span>{OPEN_TAB}</a></li>"#,
                url = esc(s.url),
                name = esc(s.name),
                icon = s.icon
            )
        })
        .collect()
}

fn profile() -> String {
    let intro: String = INTRO.iter().map(|l| format!("<p>{}</p>", esc(l))).collect();
    format!(
        r##"<section class="perfil" id="acerca" aria-labelledby="nombre">
  <div class="cab">
    <div class="avatar"><img src="/perfil.jpg" alt="Foto de perfil de {name}" width="512" height="512" fetchpriority="high" decoding="async"></div>
    <div class="ident">
      <h1 class="nombre" id="nombre">{name}</h1>
      <p class="lugar">{PIN}<span>{place}</span></p>
    </div>
  </div>
  <div class="intro">{intro}</div>
</section>"##,
        name = esc(NAME),
        place = esc(PLACE),
    )
}

fn map() -> String {
    let paths: String = DEPARTAMENTOS
        .iter()
        .map(|d| {
            format!(
                r#"<path class="depto" d="{}"><title>{}</title></path>"#,
                d.d,
                esc(d.name)
            )
        })
        .collect();
    format!(
        r##"<section class="sec" id="colombia" aria-labelledby="h-map">
  <h2 id="h-map">Te presento mi país</h2>
  <div class="pais">
    <p>La independencia de Colombia se proclamó en Santa Fe de Bogotá el 20 de julio de 1810 y quedó sellada con la batalla de Boyacá, el 7 de agosto de 1819. Hoy el país se rige por la Constitución Política de 1991.</p>
    <p>Al entrar al territorio, los Andes se abren en tres cordilleras, la Occidental, la Central y la Oriental, y dejan entre ellas los valles de los ríos Cauca y Magdalena. Junto al Caribe se levanta la Sierra Nevada de Santa Marta, separada de los Andes, y hacia el oriente el terreno se aplana en los Llanos y la Amazonía.</p>
  </div>
  <figure class="mapa">
    <div class="mapa-cabeza">
      <p class="mapa-cifras"><span><b>33</b> departamentos</span><span><b>1.122</b> unidades municipales</span></p>
      <p class="mapa-estado" role="status"></p>
    </div>
    <div class="mapa-controles" hidden></div>
    <div class="mapa-lienzo">
      <svg class="mapa-svg" viewBox="0 0 {w} {h}" role="img" aria-labelledby="mapa-t" focusable="false">
        <title id="mapa-t">Mapa de Colombia por departamentos y municipios</title>
        <g class="deptos" fill-rule="evenodd">{paths}</g>
      </svg>
    </div>
    <noscript><p class="nota">Con JavaScript activado el mapa añade los municipios, el acercamiento por departamento y la búsqueda.</p></noscript>
  </figure>
</section>"##,
        w = VIEW_W,
        h = VIEW_H,
    )
}

fn footer() -> String {
    format!(
        r##"<section class="contacto" id="contacto" aria-label="Contacto y redes">
  <ul class="redes">{MAIL_LI}{socials}</ul>
</section>
<footer class="pie">
  <div class="cover cover-pie" aria-hidden="true"><img src="/relieve-portada.png" alt="" width="1440" height="411" loading="lazy" decoding="async"></div>
  <div class="pie-fila">
  <p class="derechos">© Todos los derechos reservados. <svg class="bandera" width="18" height="12" viewBox="0 0 18 12" role="img" aria-label="Colombia"><clipPath id="bandera-co"><rect width="18" height="12" rx="2"/></clipPath><g clip-path="url(#bandera-co)"><rect width="18" height="6" fill="#FCD116"/><rect y="6" width="18" height="3" fill="#003893"/><rect y="9" width="18" height="3" fill="#CE1126"/></g></svg></p>
  <div class="pie-acciones">
    <label class="tema" title="Cambiar tema"><input id="tema" type="checkbox" class="oculto"><svg class="tema-ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><mask id="tema-luna"><rect width="24" height="24" fill="#fff"/><circle class="tema-corte" cx="12" cy="12" r="7.5" fill="#000"/></mask><circle class="tema-disco" cx="12" cy="12" r="4.4" mask="url(#tema-luna)"/><path class="tema-rayos" d="M12 2.8v2.2M12 19v2.2M2.8 12H5M19 12h2.2M5.5 5.5l1.6 1.6M16.9 16.9l1.6 1.6M5.5 18.5l1.6-1.6M16.9 7.1l1.6-1.6"/><path class="tema-estrellas" d="M17.6 4.9v2.6M16.3 6.2h2.6M20.6 8.8v1.6M19.8 9.6h1.6"/></svg><span class="oculto">Cambiar entre tema claro y oscuro</span></label>
    <a class="arriba" href="#inicio" title="Volver arriba"><svg class="arriba-ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M12 19.2V5.6M6.2 11.4 12 5.6l5.8 5.8"/></svg><span class="oculto">Volver arriba</span></a>
  </div>
  </div>
  <p class="creditos"><a href="/privacidad">Aviso de privacidad</a></p>
</footer>"##,
        socials = socials(),
    )
}

pub fn render() -> String {
    format!(
        r#"{head}
<body id="inicio">
<div class="hoja">
{bar}
<main>
  <div class="cover"><img src="/relieve-portada.png" alt="Relieve sombreado de las cordilleras colombianas" width="1440" height="411" fetchpriority="high" decoding="async"></div>
  {profile}
  {map}
</main>
{footer}
</div>
<script src="/mapa.js?v=7" defer></script>
</body>
</html>"#,
        head = head(NAME, true),
        bar = bar(),
        profile = profile(),
        map = map(),
        footer = footer(),
    )
}

/// Aviso de privacidad: qué recoge el sitio, qué servicios de terceros carga el navegador y de dónde
/// salen la tipografía, los mapas y el relieve. Todo lo que dice se puede comprobar en el código.
pub fn privacy() -> String {
    format!(
        r##"{head}
<body id="inicio">
<div class="hoja">
{bar}
<main class="aviso" id="acerca">
  <h1>Aviso de privacidad</h1>
  <p class="aviso-fecha">Actualizado el 23 de diciembre de 2026.</p>

  <section aria-labelledby="av-datos">
    <h2 id="av-datos">Datos de quien visita</h2>
    <p>Este sitio no usa cookies, no tiene analítica ni formularios y no guarda datos de quien lo visita. El botón de tema cambia la apariencia solo en la página abierta y no recuerda la elección. El ícono del correo abre el programa de correo del visitante; el sitio no recibe ni almacena nada de ese mensaje.</p>
    <p>El sitio se sirve desde Cloudflare Workers. Como cualquier servidor web, Cloudflare procesa datos técnicos de cada conexión, como la dirección IP, según su propia política de privacidad.</p>
  </section>

  <section aria-labelledby="av-terceros">
    <h2 id="av-terceros">Servicios de terceros que carga el navegador</h2>
    <p>Solo el mapa de «Te presento mi país» pide datos a otros servidores, directamente desde el navegador del visitante. Cada uno recibe la dirección IP y el dominio de este sitio, no la página completa:</p>
    <ul>
      <li><a href="https://openfreemap.org" rel="noopener noreferrer" target="_blank">OpenFreeMap</a>{OPEN_TAB} (tiles.openfreemap.org): teselas vectoriales del mapa base y tipografía Noto Sans de las etiquetas. Los datos del mapa base son de <a href="https://www.openstreetmap.org/copyright" rel="noopener noreferrer" target="_blank">OpenStreetMap</a>{OPEN_TAB}, © colaboradores de OpenStreetMap, con licencia ODbL.</li>
      <li><a href="https://registry.opendata.aws/terrain-tiles/" rel="noopener noreferrer" target="_blank">Terrain Tiles</a>{OPEN_TAB} de AWS Open Data (s3.amazonaws.com): modelo de elevación con el que el navegador sombrea el relieve del mapa.</li>
      <li><a href="https://cloudless.eox.at" rel="noopener noreferrer" target="_blank">EOxCloudless</a>{OPEN_TAB} (tiles.maps.eox.at): imagen satelital, solo si se elige la capa «Satélite». EOxCloudless, de EOX IT Services GmbH, contiene datos modificados de Copernicus Sentinel 2022 y se usa con la licencia CC BY-NC-SA 4.0 para uso no comercial.</li>
    </ul>
  </section>

  <section aria-labelledby="av-mapa">
    <h2 id="av-mapa">El mapa</h2>
    <p>El visor es <a href="https://maplibre.org" rel="noopener noreferrer" target="_blank">MapLibre GL JS</a>{OPEN_TAB} 6.23.1, con licencia BSD de tres cláusulas, servido desde este mismo sitio. Encima del mapa base van los límites de los departamentos y municipios del DANE (marco geoestadístico 2020), publicados por <a href="https://www.geoboundaries.org" rel="noopener noreferrer" target="_blank">geoBoundaries</a>{OPEN_TAB} con licencia CC BY 4.0 y simplificados para la web. Los 33 departamentos incluyen a Bogotá, Distrito Capital, y las 1.122 unidades municipales cuentan las áreas no municipalizadas. Los límites se proyectan en Web Mercator y se dejan de dibujar al acercarse a las calles, donde la simplificación ya no es precisa.</p>
  </section>

  <section aria-labelledby="av-relieve">
    <h2 id="av-relieve">El relieve</h2>
    <p>El relieve de la portada y del pie es un sombreado calculado con las teselas Terrarium de nivel de zoom 7 de Terrain Tiles, con luz del noroeste a 38° de altura y una exageración vertical de 2,6. En el mapa interactivo, MapLibre calcula el sombreado en el navegador a partir de las mismas teselas.</p>
  </section>

  <section aria-labelledby="av-tipo">
    <h2 id="av-tipo">Tipografía</h2>
    <p>El texto usa Google Sans Flex, servida desde este sitio y no desde Google Fonts, con la <a href="/fuentes/OFL.txt">licencia SIL Open Font License 1.1</a>.</p>
  </section>

  <section aria-labelledby="av-contacto">
    <h2 id="av-contacto">Contacto</h2>
    <p>Para cualquier pregunta sobre este aviso, el ícono del correo en la página principal abre un mensaje nuevo. <a href="/correo">Escribir un correo</a>.</p>
  </section>

  <p><a class="volver-inicio" href="/">Volver al inicio</a></p>
</main>
{footer}
</div>
</body>
</html>"##,
        head = head(&format!("Aviso de privacidad · {NAME}"), false),
        bar = bar(),
        footer = footer(),
    )
}

pub fn not_found() -> String {
    format!(
        r#"{head}
<body id="inicio"><div class="hoja">{bar}<main class="falta" id="acerca"><h1>No encontramos esta página</h1><p>La dirección no existe o cambió de lugar.</p><a class="pildora" href="/">Volver al inicio</a></main>{footer}</div></body></html>"#,
        head = head("Página no encontrada", false),
        bar = bar(),
        footer = footer()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_neutralizes_markup() {
        assert_eq!(
            esc(r#"<a href="x">'&'</a>"#),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
    }

    #[test]
    fn not_found_links_home_and_loads_no_script() {
        let body = not_found();
        assert!(body.contains("href=\"/\""));
        assert!(!body.contains("<script"));
    }

    #[test]
    fn tab_title_is_the_name_and_bar_has_the_condor_and_name() {
        let body = render();
        assert!(body.contains("<title>Jhan Castrellón</title>"));
        let bar = body
            .split("<header class=\"barra\">")
            .nth(1)
            .unwrap()
            .split("</header>")
            .next()
            .unwrap();
        assert!(bar.contains("class=\"condor\""));
        assert!(bar.contains("<span>Jhan Castrellón</span>"));
        assert!(!bar.contains("<nav"));
    }

    #[test]
    fn mail_and_socials_sit_together_above_the_footer() {
        let body = render();
        let fila = body
            .split("class=\"contacto\"")
            .nth(1)
            .unwrap()
            .split("<footer")
            .next()
            .unwrap();
        assert!(fila.contains("href=\"/correo\""));
        assert!(fila.find("/correo").unwrap() < fila.find("x.com/jhancastrellon").unwrap());
        let perfil = body
            .split("id=\"acerca\"")
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        assert!(
            !perfil.contains("class=\"red"),
            "las redes ya no van en el perfil"
        );
    }

    #[test]
    fn has_no_quotes() {
        let body = render();
        assert!(!body.contains("<blockquote"));
        assert!(!body.contains("<cite"));
    }

    #[test]
    fn socials_follow_x_instagram_facebook_threads() {
        let body = render();
        let pos: Vec<usize> = [
            "x.com/jhancastrellon",
            "instagram.com/jhancastrellon",
            "facebook.com/jhancastrellon",
            "threads.com/@jhancastrellon",
        ]
        .iter()
        .map(|n| body.find(n).expect(n))
        .collect();
        assert!(pos.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn bar_has_only_the_mark_and_anchors_exist() {
        let body = render();
        assert!(
            !body.contains("<nav"),
            "la barra ya no lleva enlaces de texto"
        );
        for id in ["inicio", "acerca", "colombia"] {
            assert!(body.contains(&format!("id=\"{id}\"")), "ancla #{id}");
        }
        assert!(body.contains("href=\"#inicio\""));
    }

    #[test]
    fn experience_is_gone_and_the_map_presents_the_country() {
        let body = render();
        assert!(body.contains("Te presento mi país"));
        for gone in [
            "id=\"experiencia\"",
            "Experiencia",
            "Ver los 33 departamentos",
            "relieve-mapa.png",
            "relieve-colombia.png",
            "enamorado",
            "Pasa el cursor",
        ] {
            assert!(!body.contains(gone), "sigue en la página: {gone}");
        }
    }

    #[test]
    fn external_links_are_safe() {
        let body = render();
        for chunk in body.split("<a ").skip(1) {
            let tag = chunk.split('>').next().unwrap_or("");
            if tag.contains("target=\"_blank\"") {
                assert!(tag.contains("noopener"), "falta noopener en: {tag}");
            }
        }
    }
}
