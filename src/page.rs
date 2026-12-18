//! Plantilla HTML. Todo texto de `content` pasa por `esc`.
//!
//! No hay atributos `style` ni manejadores en línea: la CSP solo admite un script del propio origen
//! (`/mapa.js`) y hojas de estilo externas.

use crate::content::{HANDLE, INTRO, LOVE, NAME, PLACE, ROLE, SOCIAL, WORK};
use crate::departamentos::{DEPARTAMENTOS, VIEW_H, VIEW_W};

const DESCRIPTION: &str =
    "Jhan Castrellón: análisis de datos, riesgo territorial e investigación. \
Relieve de las cordilleras y mapa de Colombia con sus departamentos y municipios.";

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

fn head(title: &str) -> String {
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
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta name="twitter:card" content="summary">
<meta name="twitter:creator" content="{handle}">
<meta name="theme-color" content="#f6f6f4" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#050505" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Hanken+Grotesk:wght@400;500;600&amp;display=swap">
<link rel="stylesheet" href="/styles.css?v=30">
</head>"##,
        title = esc(title),
        desc = esc(DESCRIPTION),
        name = esc(NAME),
        handle = esc(HANDLE),
    )
}

/// Flecha de salida compartida por los enlaces externos.
const GO: &str = r#"<svg class="go" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 17 17 7M8.5 7H17v8.5"/></svg>"#;
/// Logo: cóndor andino planeando, visto de frente con las plumas primarias separadas.
const MARK: &str = r#"<svg viewBox="0 0 48 20" aria-hidden="true"><path d="M24 1.2C25.4 1.2 26 2.2 25.8 3.4L26.2 4.8C32 3.4 40 2.2 47.6 3L43.4 5.6 46.4 5.8 41.2 7.4 44.2 8.4 39.2 9.2 41.8 10.6 37 10.6 39 12.2 33.4 11.6 30 12.6 28.4 12.8 27.2 15.6 28 18.6 24 17.2 20 18.6 20.8 15.6 19.6 12.8 18 12.6 14.6 11.6 9 12.2 11 10.6 6.2 10.6 8.8 9.2 3.8 8.4 6.8 7.4 1.6 5.8 4.6 5.6 .4 3C8 2.2 16 3.4 21.8 4.8L22.2 3.4C22 2.2 22.6 1.2 24 1.2Z"/></svg>"#;
const PIN: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 21.2s-6.3-5.4-6.3-10.6a6.3 6.3 0 0 1 12.6 0c0 5.2-6.3 10.6-6.3 10.6Z"/><circle cx="12" cy="10.4" r="2.2"/></svg>"#;
const OPEN_TAB: &str = r#"<span class="oculto"> (se abre en una pestaña nueva)</span>"#;

fn bar() -> String {
    format!(
        r##"<header class="barra">
  <a class="marca" href="#inicio" aria-label="{name}: inicio">{MARK}<span>Jhan</span></a>
  <nav aria-label="Secciones"><a class="nav-acerca" href="#acerca">Acerca de</a><a href="#experiencia">Experiencia</a><a href="#relieve">Relieve</a><a href="#mapa">Mapa</a></nav>
</header>"##,
        name = esc(NAME)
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
      <p class="rol">{role}</p>
      <p class="lugar">{PIN}<span>{place}</span></p>
    </div>
  </div>
  <div class="intro">{intro}</div>
  <div class="acciones">
    <a class="pildora" href="/correo">Escríbeme{GO}</a>
    <ul class="redes">{socials}</ul>
  </div>
</section>"##,
        name = esc(NAME),
        role = esc(ROLE),
        place = esc(PLACE),
        socials = socials(),
    )
}

fn experience() -> String {
    let rows: String = WORK
        .iter()
        .map(|w| {
            format!(
                r#"<li class="fila"><span class="ficha"><svg viewBox="0 0 24 24" aria-hidden="true">{icon}</svg></span><div><h3>{title}</h3><p>{line}</p><p class="etq">{tags}</p></div></li>"#,
                icon = w.icon,
                title = esc(w.title),
                line = esc(w.line),
                tags = esc(w.tags),
            )
        })
        .collect();
    format!(
        r#"<section class="sec" id="experiencia" aria-labelledby="h-exp"><h2 id="h-exp">Experiencia</h2><ul class="filas">{rows}</ul></section>"#
    )
}

fn relief() -> &'static str {
    r##"<section class="sec" id="relieve" aria-labelledby="h-rel">
  <h2 id="h-rel">Relieve</h2>
  <div class="relieve">
    <figure class="relieve-fig">
      <div class="sil"><img src="/relieve-colombia.png" alt="Relieve sombreado de Colombia recortado a sus fronteras: tres cordilleras andinas, la Sierra Nevada de Santa Marta y las llanuras del oriente" width="900" height="1261" loading="lazy" decoding="async"></div>
      <figcaption>Sombreado calculado con luz del noroeste.</figcaption>
    </figure>
    <div class="relieve-txt">
      <p>Al entrar a Colombia, los Andes se abren en tres cordilleras y dejan entre ellas los valles de los ríos Cauca y Magdalena. Hacia el oriente el terreno se aplana en los Llanos y la Amazonía.</p>
      <dl class="cordilleras">
        <div><dt>Cordillera Occidental</dt><dd>Separa el valle del Cauca de la costa del Pacífico.</dd></div>
        <div><dt>Cordillera Central</dt><dd>Corre entre los valles del Cauca y del Magdalena.</dd></div>
        <div><dt>Cordillera Oriental</dt><dd>La más ancha; se abre hacia los Llanos y sostiene los altiplanos de Cundinamarca y Boyacá.</dd></div>
        <div><dt>Sierra Nevada de Santa Marta</dt><dd>Macizo costero junto al Caribe, separado de los Andes.</dd></div>
      </dl>
    </div>
  </div>
</section>"##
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
    let names: String = DEPARTAMENTOS
        .iter()
        .map(|d| format!("<li>{}</li>", esc(d.name)))
        .collect();
    format!(
        r##"<section class="sec" id="mapa" aria-labelledby="h-map">
  <h2 id="h-map">Mapa</h2>
  <p class="lead">Colombia en <span class="cifra">33</span> departamentos y <span class="cifra">1.122</span> unidades municipales, incluidas las áreas no municipalizadas.</p>
  <figure class="mapa">
    <div class="mapa-controles" hidden></div>
    <div class="mapa-info">
      <p class="mapa-hover" aria-hidden="true">Pasa el cursor por un departamento para ver su nombre.</p>
      <p class="mapa-estado" role="status"></p>
    </div>
    <div class="mapa-lienzo">
      <svg class="mapa-svg" viewBox="0 0 {w} {h}" role="img" aria-labelledby="mapa-t" focusable="false">
        <title id="mapa-t">Mapa de Colombia por departamentos</title>
        <image class="mapa-relieve" href="/relieve-mapa.png" x="0" y="0" width="{w}" height="{h}" preserveAspectRatio="none"/>
        <g class="deptos" fill-rule="evenodd">{paths}</g>
      </svg>
    </div>
    <ul class="leyenda" aria-label="Altitud del relieve"><li><i class="alt-a"></i>0–500 m</li><li><i class="alt-b"></i>500–1.200 m</li><li><i class="alt-c"></i>1.200–2.300 m</li><li><i class="alt-d"></i>2.300–3.600 m</li><li><i class="alt-e"></i>más de 3.600 m</li></ul>
    <noscript><p class="nota">Con JavaScript activado el mapa añade los 1.122 municipios, zoom por departamento y búsqueda. Sin él se muestran los 33 departamentos.</p></noscript>
    <details class="lista-deptos"><summary>Ver los 33 departamentos</summary><ul>{names}</ul></details>
    <figcaption>Límites administrativos: DANE (marco geoestadístico 2020), publicados por <a href="https://www.geoboundaries.org" rel="noopener noreferrer" target="_blank">geoBoundaries</a>{OPEN_TAB} con licencia CC BY 4.0. Simplificados para la web.</figcaption>
  </figure>
</section>"##,
        w = VIEW_W,
        h = VIEW_H,
    )
}

fn closing() -> String {
    format!(
        r#"<section class="cierre" aria-label="Contacto">
  <p class="lema">{love}</p>
  <a class="pildora" href="/correo">Escríbeme{GO}</a>
  <div class="cover cover-pie" aria-hidden="true"><img src="/relieve-portada.png" alt="" width="1440" height="411" loading="lazy" decoding="async"></div>
</section>"#,
        love = esc(LOVE)
    )
}

fn footer() -> String {
    format!(
        r##"<footer class="pie">
  <p class="derechos">© Todos los derechos reservados. <svg class="bandera" width="18" height="12" viewBox="0 0 18 12" role="img" aria-label="Colombia"><clipPath id="bandera-co"><rect width="18" height="12" rx="2"/></clipPath><g clip-path="url(#bandera-co)"><rect width="18" height="6" fill="#FCD116"/><rect y="6" width="18" height="3" fill="#003893"/><rect y="9" width="18" height="3" fill="#CE1126"/></g></svg></p>
  <p class="creditos">Relieve calculado a partir de <a href="https://registry.opendata.aws/terrain-tiles/" rel="noopener noreferrer" target="_blank">Terrain Tiles</a>{OPEN_TAB} de AWS Open Data.</p>
  <div class="pie-acciones">
    <label class="tema" title="Cambiar tema"><input id="tema" type="checkbox" class="oculto"><svg class="tema-ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><mask id="tema-luna"><rect width="24" height="24" fill="#fff"/><circle class="tema-corte" cx="12" cy="12" r="7.5" fill="#000"/></mask><circle class="tema-disco" cx="12" cy="12" r="4.4" mask="url(#tema-luna)"/><path class="tema-rayos" d="M12 2.8v2.2M12 19v2.2M2.8 12H5M19 12h2.2M5.5 5.5l1.6 1.6M16.9 16.9l1.6 1.6M5.5 18.5l1.6-1.6M16.9 7.1l1.6-1.6"/><path class="tema-estrellas" d="M17.6 4.9v2.6M16.3 6.2h2.6M20.6 8.8v1.6M19.8 9.6h1.6"/></svg><span class="oculto">Cambiar entre tema claro y oscuro</span></label>
    <a class="arriba" href="#inicio" title="Volver arriba"><svg class="arriba-ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M12 19.2V5.6M6.2 11.4 12 5.6l5.8 5.8"/></svg><span class="oculto">Volver arriba</span></a>
  </div>
</footer>"##
    )
}

pub fn render() -> String {
    format!(
        r#"{head}
<body id="inicio">
<div class="fondo">
<div class="hoja">
{bar}
<main>
  <div class="cover"><img src="/relieve-portada.png" alt="Relieve sombreado de las cordilleras colombianas" width="1440" height="411" fetchpriority="high" decoding="async"></div>
  {profile}
  {experience}
  {relief}
  {map}
  {closing}
</main>
{footer}
</div>
</div>
<script src="/mapa.js?v=3" defer></script>
</body>
</html>"#,
        head = head(&format!("{NAME} · Datos, territorio e investigación")),
        bar = bar(),
        profile = profile(),
        experience = experience(),
        relief = relief(),
        map = map(),
        closing = closing(),
        footer = footer(),
    )
}

pub fn not_found() -> String {
    format!(
        r#"{head}
<body id="inicio"><div class="fondo"><div class="hoja">{bar}<main class="falta"><h1>No encontramos esta página</h1><p>La dirección no existe o cambió de lugar.</p><a class="pildora" href="/">Volver al inicio</a></main>{footer}</div></div></body></html>"#,
        head = head("Página no encontrada"),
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
    fn every_section_in_the_bar_exists() {
        let body = render();
        for id in ["inicio", "acerca", "experiencia", "relieve", "mapa"] {
            assert!(body.contains(&format!("href=\"#{id}\"")), "enlace a #{id}");
            assert!(body.contains(&format!("id=\"{id}\"")), "ancla #{id}");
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
