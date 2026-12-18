//! Sitio personal de Jhan Castrellón servido desde un Cloudflare Worker.
//! La lógica (rutas, cabeceras, HTML) es Rust puro y se prueba en el host;
//! solo el adaptador `edge` depende del runtime de Workers.
//!
//! El único JavaScript del sitio es `assets/mapa.js`, que añade zoom, búsqueda y detalle municipal
//! al mapa de Colombia. La página completa funciona sin él.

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
const RELIEVE_COLOMBIA: &[u8] = include_bytes!("../assets/relieve-colombia.png");
const RELIEVE_MAPA: &[u8] = include_bytes!("../assets/relieve-mapa.png");
const PERFIL: &[u8] = include_bytes!("../assets/perfil.jpg");
const ROBOTS: &str = "User-agent: *\nDisallow: /correo\n";

const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const NO_CACHE: &str = "no-cache";
const NO_STORE: &str = "no-store";
const LONG_CACHE: &str = "public, max-age=86400";

/// Cabeceras de seguridad aplicadas a toda respuesta.
/// Solo se permite un script del propio origen; sin `unsafe-inline` ni `unsafe-eval`.
pub const SECURITY_HEADERS: [(&str, &str); 7] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; script-src 'self'; connect-src 'self'; \
         style-src 'self' https://fonts.googleapis.com; font-src https://fonts.gstatic.com; \
         img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; \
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
        "/relieve-portada.png" => reply(200, "image/png", LONG_CACHE, RELIEVE_PORTADA),
        "/relieve-colombia.png" => reply(200, "image/png", LONG_CACHE, RELIEVE_COLOMBIA),
        "/relieve-mapa.png" => reply(200, "image/png", LONG_CACHE, RELIEVE_MAPA),
        "/perfil.jpg" => reply(200, "image/jpeg", LONG_CACHE, PERFIL),
        "/favicon.svg" => reply(200, "image/svg+xml", LONG_CACHE, FAVICON),
        "/robots.txt" => reply(200, TEXT, LONG_CACHE, ROBOTS),
        _ => reply(404, HTML, NO_CACHE, page::not_found()),
    }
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
    fn home_has_one_icon_per_network_and_the_love_line() {
        let r = route("GET", "/");
        let body = r.text();
        assert_eq!(body.matches("class=\"red\"").count(), content::SOCIAL.len());
        assert!(body.contains("Cada día más enamorado de Colombia y sus paisajes."));
        for w in &content::WORK {
            assert!(body.contains(w.title), "falta {}", w.title);
        }
    }

    #[test]
    fn only_the_map_script_is_allowed() {
        let r = route("GET", "/");
        let body = r.text();
        assert_eq!(body.matches("<script").count(), 1);
        assert!(body.contains("<script src=\"/mapa.js"));
        assert!(!body.contains(" onclick="));
        // Sin atributos `style`: la CSP no permite estilos en línea.
        assert!(!body.contains(" style=\""));
    }

    #[test]
    fn page_draws_every_department_and_credits_the_data() {
        let r = route("GET", "/");
        let body = r.text();
        assert_eq!(
            body.matches("class=\"depto\"").count(),
            departamentos::DEPARTAMENTOS.len()
        );
        assert_eq!(departamentos::DEPARTAMENTOS.len(), 33);
        assert!(body.contains("geoBoundaries"));
        assert!(body.contains("Terrain Tiles"));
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
    fn email_never_leaves_the_redirect() {
        let paths = [
            "/",
            "/styles.css",
            "/mapa.js",
            "/municipios.json",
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
        assert_eq!(route("GET", "/favicon.svg").content_type, "image/svg+xml");
        let foto = route("GET", "/perfil.jpg");
        assert_eq!(foto.content_type, "image/jpeg");
        assert_eq!(&foto.body[..3], &[0xff, 0xd8, 0xff]);
        for p in [
            "/relieve-portada.png",
            "/relieve-colombia.png",
            "/relieve-mapa.png",
        ] {
            let r = route("GET", p);
            assert_eq!(r.content_type, "image/png");
            assert_eq!(
                &r.body[..8],
                &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
            );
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
        assert!(csp.contains("connect-src 'self'"));
        assert!(!csp.contains("unsafe-inline"));
        assert!(!csp.contains("unsafe-eval"));
        assert!(csp.contains("frame-ancestors 'none'"));
    }
}
