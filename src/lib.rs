//! Sitio personal de Jhan Castrellón servido desde un Cloudflare Worker.
//! La lógica (rutas, cabeceras, HTML) es Rust puro y se prueba en el host;
//! solo el adaptador `edge` depende del runtime de Workers.
//!
//! El único JavaScript del sitio es `assets/mapa.js`, que añade zoom, búsqueda y detalle municipal
//! al mapa de Colombia. La página completa funciona sin él. La fuente va autoalojada.

pub mod condor;
pub mod content;
pub mod departamentos;
pub mod page;

/// Respuesta independiente del runtime.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub content_type: &'static str,
    pub cache: &'static str,
    pub location: Option<String>,
    pub body: Vec<u8>,
}

impl Reply {
    /// Cuerpo como texto. Solo para pruebas: falla en voz alta si no es UTF-8.
    #[cfg(test)]
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.body).expect("cuerpo UTF-8")
    }
}

const CSS: &str = include_str!("../assets/styles.css");
const MAP_JS: &str = include_str!("../assets/mapa.js");
const MUNICIPIOS: &str = include_str!("../assets/municipios.json");
const FAVICON: &str = include_str!("../assets/favicon.svg");
const RELIEVE_PORTADA: &[u8] = include_bytes!("../assets/relieve-portada.png");
const PERFIL: &[u8] = include_bytes!("../assets/perfil.jpg");
/// Google Sans Flex (ejes de peso y tamaño óptico), subconjunto latino, SIL Open Font License 1.1.
const FUENTE: &[u8] = include_bytes!("../assets/fuentes/google-sans-flex.woff2");
const FUENTE_LICENCIA: &str = include_str!("../assets/fuentes/OFL.txt");
/// MapLibre GL JS 6.23.1 (licencia BSD de tres cláusulas), sin los comentarios de mapas de fuente.
const ML_JS: &str = include_str!("../assets/vendor/maplibre/maplibre-gl.mjs");
const ML_WORKER: &str = include_str!("../assets/vendor/maplibre/maplibre-gl-worker.mjs");
const ML_CSS: &str = include_str!("../assets/vendor/maplibre/maplibre-gl.css");
const ML_LICENCIA: &str = include_str!("../assets/vendor/maplibre/LICENSE.txt");
const ROBOTS: &str = "User-agent: *\nDisallow: /correo\n";

const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const NO_CACHE: &str = "no-cache";
const NO_STORE: &str = "no-store";
const LONG_CACHE: &str = "public, max-age=86400";

/// Cabeceras de seguridad aplicadas a toda respuesta.
/// Scripts, estilos y fuentes solo del propio origen; sin `unsafe-inline` ni `unsafe-eval`.
/// El mapa pide teselas a OpenFreeMap, Terrain Tiles (AWS) y EOxCloudless; su worker es del propio origen.
pub const SECURITY_HEADERS: [(&str, &str); 7] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; script-src 'self'; worker-src 'self'; \
         connect-src 'self' https://tiles.openfreemap.org https://s3.amazonaws.com https://tiles.maps.eox.at; \
         style-src 'self'; font-src 'self'; img-src 'self' data: blob:; \
         base-uri 'none'; form-action 'none'; frame-ancestors 'none'; \
         upgrade-insecure-requests",
    ),
    (
        "Strict-Transport-Security",
        "max-age=63072000; includeSubDomains; preload",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    (
        "Permissions-Policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    ),
];

/// Resuelve una petición GET/HEAD a partir de su ruta.
pub fn route(method: &str, path: &str) -> Reply {
    if method != "GET" && method != "HEAD" {
        return reply(405, TEXT, NO_CACHE, "Método no permitido");
    }
    match path {
        "/" | "/index.html" => reply(200, HTML, NO_CACHE, page::render()),
        // El correo solo existe en esta redirección, nunca en el HTML.
        "/correo" => Reply {
            location: Some(format!("mailto:{}", content::EMAIL)),
            ..reply(302, TEXT, NO_STORE, "")
        },
        "/styles.css" => reply(200, "text/css; charset=utf-8", LONG_CACHE, CSS),
        "/mapa.js" => reply(200, "text/javascript; charset=utf-8", LONG_CACHE, MAP_JS),
        "/municipios.json" => reply(
            200,
            "application/json; charset=utf-8",
            LONG_CACHE,
            MUNICIPIOS,
        ),
        "/privacidad" => reply(200, HTML, NO_CACHE, page::privacy()),
        "/mapa/maplibre-gl.mjs" => reply(200, "text/javascript; charset=utf-8", LONG_CACHE, ML_JS),
        "/mapa/maplibre-gl-worker.mjs" => {
            reply(200, "text/javascript; charset=utf-8", LONG_CACHE, ML_WORKER)
        }
        "/mapa/maplibre-gl.css" => reply(200, "text/css; charset=utf-8", LONG_CACHE, ML_CSS),
        "/mapa/LICENSE.txt" => reply(200, TEXT, LONG_CACHE, ML_LICENCIA),
        "/fuentes/google-sans-flex.woff2" => reply(200, "font/woff2", LONG_CACHE, FUENTE),
        "/fuentes/OFL.txt" => reply(200, TEXT, LONG_CACHE, FUENTE_LICENCIA),
        "/relieve-portada.png" => reply(200, "image/png", LONG_CACHE, RELIEVE_PORTADA),
        "/perfil.jpg" => reply(200, "image/jpeg", LONG_CACHE, PERFIL),
        "/favicon.svg" => reply(200, "image/svg+xml", LONG_CACHE, FAVICON),
        "/colombia.svg" => reply(200, "image/svg+xml", LONG_CACHE, silueta()),
        "/robots.txt" => reply(200, TEXT, LONG_CACHE, ROBOTS),
        _ => reply(404, HTML, NO_CACHE, page::not_found()),
    }
}

/// Silueta de Colombia en un solo color, hecha con los 33 departamentos. La usa la transición del tema
/// como máscara; el trazo cierra las juntas entre departamentos.
fn silueta() -> String {
    let paths: String = departamentos::DEPARTAMENTOS.iter().map(|d| d.d).collect();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><path d="{paths}" fill="#000" stroke="#000" stroke-width="8" stroke-linejoin="round"/></svg>"##,
        w = departamentos::VIEW_W,
        h = departamentos::VIEW_H,
    )
}

fn reply(
    status: u16,
    content_type: &'static str,
    cache: &'static str,
    body: impl Into<Vec<u8>>,
) -> Reply {
    Reply {
        status,
        content_type,
        cache,
        location: None,
        body: body.into(),
    }
}

#[cfg(target_arch = "wasm32")]
mod edge {
    use worker::{event, Context, Env, Request, Response, Result};

    #[event(fetch)]
    async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        let r = super::route(req.method().as_ref(), &path);
        let mut res = Response::from_bytes(r.body)?.with_status(r.status);
        let h = res.headers_mut();
        h.set("Content-Type", r.content_type)?;
        h.set("Cache-Control", r.cache)?;
        if let Some(loc) = &r.location {
            h.set("Location", loc)?;
        }
        for (k, v) in super::SECURITY_HEADERS {
            h.set(k, v)?;
        }
        Ok(res)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_hides_email_and_offers_mail_link() {
        let r = route("GET", "/");
        let body = r.text();
        assert!(body.contains("Jhan Castrellón"));
        assert!(!body.contains(content::EMAIL));
        assert!(body.contains("href=\"/correo\""));
        assert!(body.contains("Escríbeme"));
    }

    #[test]
    fn correo_redirects_to_mailto_without_cache() {
        let r = route("GET", "/correo");
        assert_eq!(r.status, 302);
        assert_eq!(r.cache, NO_STORE);
        assert_eq!(
            r.location.as_deref(),
            Some("mailto:contacto@jhancastrellon.com")
        );
    }

    #[test]
    fn home_has_one_icon_per_network() {
        let r = route("GET", "/");
        let body = r.text();
        assert_eq!(body.matches("class=\"red\"").count(), content::SOCIAL.len());
    }

    #[test]
    fn only_the_map_script_is_allowed() {
        let body = route("GET", "/").text().to_owned();
        assert_eq!(body.matches("<script").count(), 1);
        assert!(body.contains("<script src=\"/mapa.js"));
        assert!(!body.contains(" onclick="));
        // Sin atributos `style`: la CSP no permite estilos en línea.
        assert!(!body.contains(" style=\""));
    }

    #[test]
    fn page_draws_every_department_and_credits_the_data() {
        let body = route("GET", "/").text().to_owned();
        assert_eq!(
            body.matches("class=\"depto\"").count(),
            departamentos::DEPARTAMENTOS.len()
        );
        assert_eq!(departamentos::DEPARTAMENTOS.len(), 33);
        let aviso = route("GET", "/privacidad").text().to_owned();
        assert!(aviso.contains("geoBoundaries"));
        assert!(aviso.contains("MapLibre"));
        assert!(aviso.contains("OpenStreetMap"));
        assert!(aviso.contains("EOxCloudless"));
    }

    #[test]
    fn municipal_data_matches_the_inline_map() {
        // El mapa interactivo y el SVG en línea deben compartir el mismo `viewBox`.
        let want = format!(
            "{{\"v\":1,\"w\":{},\"h\":{},",
            departamentos::VIEW_W,
            departamentos::VIEW_H
        );
        assert!(MUNICIPIOS.starts_with(&want), "viewBox distinto");
        assert!(MUNICIPIOS.contains("\"Antioquia\""));
        assert!(MUNICIPIOS.contains("\"San Andrés"));
    }

    #[test]
    fn municipal_data_has_every_unit_and_the_page_says_so() {
        // Cada municipio termina su trazo con `z"]`; el texto de la página debe coincidir con los datos.
        let units = MUNICIPIOS.matches("z\"]").count();
        assert_eq!(units, 1122);
        assert!(route("GET", "/").text().contains("1.122"));
    }

    #[test]
    fn privacy_notice_credits_the_relief_and_the_font() {
        let home = route("GET", "/").text().to_owned();
        assert!(home.contains("href=\"/privacidad\""));
        let body = route("GET", "/privacidad").text().to_owned();
        assert!(body.contains("Terrain Tiles"));
        assert!(body.contains("Google Sans Flex"));
        assert!(body.contains("href=\"/fuentes/OFL.txt\""));
        assert!(!body.contains("<script"));
        assert!(route("GET", "/fuentes/OFL.txt")
            .text()
            .contains("SIL Open Font License"));
    }

    #[test]
    fn email_never_leaves_the_redirect() {
        let paths = [
            "/",
            "/styles.css",
            "/mapa.js",
            "/municipios.json",
            "/fuentes/OFL.txt",
            "/favicon.svg",
            "/robots.txt",
            "/no-existe",
        ];
        for p in paths {
            let r = route("GET", p);
            let body = String::from_utf8_lossy(&r.body);
            assert!(!body.contains(content::EMAIL), "{p} imprime el correo");
            assert!(!body.contains("contacto@"), "{p} imprime el correo");
        }
    }

    #[test]
    fn assets_have_their_types() {
        assert_eq!(
            route("GET", "/styles.css").content_type,
            "text/css; charset=utf-8"
        );
        assert_eq!(
            route("GET", "/mapa.js").content_type,
            "text/javascript; charset=utf-8"
        );
        assert_eq!(
            route("GET", "/municipios.json").content_type,
            "application/json; charset=utf-8"
        );
        assert_eq!(
            route("GET", "/mapa/maplibre-gl-worker.mjs").content_type,
            "text/javascript; charset=utf-8"
        );
        let fuente = route("GET", "/fuentes/google-sans-flex.woff2");
        assert_eq!(fuente.content_type, "font/woff2");
        assert_eq!(&fuente.body[..4], b"wOF2");
        assert_eq!(route("GET", "/favicon.svg").content_type, "image/svg+xml");
        let foto = route("GET", "/perfil.jpg");
        assert_eq!(foto.content_type, "image/jpeg");
        assert_eq!(&foto.body[..3], &[0xff, 0xd8, 0xff]);
        {
            let r = route("GET", "/relieve-portada.png");
            assert_eq!(r.content_type, "image/png");
            assert_eq!(
                &r.body[..8],
                &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
            );
        }
    }

    #[test]
    fn colombia_mask_is_one_svg_with_every_department() {
        let r = route("GET", "/colombia.svg");
        assert_eq!(r.content_type, "image/svg+xml");
        let body = r.text();
        assert!(body.starts_with("<svg"));
        assert_eq!(body.matches("<path").count(), 1);
        for d in &departamentos::DEPARTAMENTOS {
            assert!(body.contains(d.d));
        }
    }

    #[test]
    fn unknown_path_is_404_and_post_is_405() {
        assert_eq!(route("GET", "/../etc/passwd").status, 404);
        assert_eq!(route("POST", "/").status, 405);
    }

    #[test]
    fn csp_allows_only_own_script_and_forbids_framing() {
        let csp = SECURITY_HEADERS[0].1;
        assert!(csp.contains("default-src 'none'"));
        assert!(csp.contains("script-src 'self';"));
        assert!(csp.contains("connect-src 'self' https://tiles.openfreemap.org"));
        assert!(csp.contains("worker-src 'self'"));
        assert!(csp.contains("font-src 'self'"));
        assert!(!csp.contains("googleapis"));
        assert!(!csp.contains("unsafe-inline"));
        assert!(!csp.contains("unsafe-eval"));
        assert!(csp.contains("frame-ancestors 'none'"));
    }
}
