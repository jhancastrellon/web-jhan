//! Sitio personal de Jhan Castrellón servido desde un Cloudflare Worker.
//! La lógica (rutas, cabeceras, HTML) es Rust puro y se prueba en el host;
//! solo el adaptador `edge` depende del runtime de Workers.

pub mod content;
pub mod page;

/// Respuesta independiente del runtime.
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub content_type: &'static str,
    pub cache: &'static str,
    pub location: Option<String>,
    pub body: String,
}

const CSS: &str = include_str!("../assets/styles.css");
const SITE_JS: &str = include_str!("../assets/site.js");
const FAVICON: &str = include_str!("../assets/favicon.svg");
const ROBOTS: &str = "User-agent: *\nDisallow: /correo\n";

const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const NO_CACHE: &str = "no-cache";
const NO_STORE: &str = "no-store";
const LONG_CACHE: &str = "public, max-age=86400";

/// Cabeceras de seguridad aplicadas a toda respuesta.
pub const SECURITY_HEADERS: [(&str, &str); 7] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; script-src 'self'; style-src 'self' https://fonts.googleapis.com; \
         font-src https://fonts.gstatic.com; img-src 'self'; base-uri 'none'; \
         form-action 'none'; frame-ancestors 'none'; upgrade-insecure-requests",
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
        return reply(405, TEXT, NO_CACHE, "Método no permitido".into());
    }
    match path {
        "/" | "/index.html" => reply(200, HTML, NO_CACHE, page::render()),
        // El correo solo existe en esta redirección, nunca en el HTML.
        "/correo" => Reply {
            location: Some(format!("mailto:{}", content::EMAIL)),
            ..reply(302, TEXT, NO_STORE, String::new())
        },
        "/styles.css" => reply(200, "text/css; charset=utf-8", LONG_CACHE, CSS.into()),
        "/site.js" => reply(
            200,
            "text/javascript; charset=utf-8",
            LONG_CACHE,
            SITE_JS.into(),
        ),
        "/favicon.svg" => reply(200, "image/svg+xml", LONG_CACHE, FAVICON.into()),
        "/robots.txt" => reply(200, TEXT, LONG_CACHE, ROBOTS.into()),
        _ => reply(404, HTML, NO_CACHE, page::not_found()),
    }
}

fn reply(status: u16, content_type: &'static str, cache: &'static str, body: String) -> Reply {
    Reply {
        status,
        content_type,
        cache,
        location: None,
        body,
    }
}

#[cfg(target_arch = "wasm32")]
mod edge {
    use worker::{event, Context, Env, Request, Response, Result};

    #[event(fetch)]
    async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        let r = super::route(req.method().as_ref(), &path);
        let mut res = Response::ok(r.body)?.with_status(r.status);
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
        let body = route("GET", "/").body;
        assert!(body.contains("Jhan Castrellón"));
        assert!(!body.contains(content::EMAIL));
        assert!(body.contains("href=\"/correo\""));
        assert!(body.contains("Enviar un correo"));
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
    fn home_has_name_and_one_icon_per_network() {
        let body = route("GET", "/").body;
        assert!(body.contains("class=\"name\""));
        assert_eq!(
            body.matches("class=\"social-link\"").count(),
            content::SOCIAL.len()
        );
        assert!(!body.contains("id=\"historia\""));
        assert!(!body.contains("id=\"notas\""));
    }

    #[test]
    fn footer_has_theme_button_networks_and_rights() {
        let body = route("GET", "/").body;
        assert!(body.contains("id=\"theme\""));
        assert!(body.contains("src=\"/site.js"));
        assert!(body.contains("instagram.com/jhancastrellon"));
        assert!(!body.contains("github.com"));
        assert!(body.contains("Todos los derechos reservados"));
    }

    #[test]
    fn assets_have_their_types() {
        assert_eq!(
            route("GET", "/styles.css").content_type,
            "text/css; charset=utf-8"
        );
        assert_eq!(
            route("GET", "/site.js").content_type,
            "text/javascript; charset=utf-8"
        );
        assert_eq!(route("GET", "/favicon.svg").content_type, "image/svg+xml");
    }

    #[test]
    fn unknown_path_is_404_and_post_is_405() {
        assert_eq!(route("GET", "/../etc/passwd").status, 404);
        assert_eq!(route("POST", "/").status, 405);
    }

    #[test]
    fn csp_allows_only_own_scripts_and_no_framing() {
        let csp = SECURITY_HEADERS[0].1;
        assert!(csp.contains("default-src 'none'"));
        assert!(csp.contains("script-src 'self';"));
        assert!(!csp.contains("unsafe-inline"));
        assert!(csp.contains("frame-ancestors 'none'"));
    }
}
