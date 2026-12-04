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
    pub body: String,
}

const CSS: &str = include_str!("../assets/styles.css");
const FAVICON: &str = include_str!("../assets/favicon.svg");
const ROBOTS: &str = "User-agent: *\nAllow: /\n";

const HTML: &str = "text/html; charset=utf-8";
const NO_CACHE: &str = "no-cache";
const LONG_CACHE: &str = "public, max-age=86400";

/// Cabeceras de seguridad aplicadas a toda respuesta.
pub const SECURITY_HEADERS: [(&str, &str); 7] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; style-src 'self' https://fonts.googleapis.com; \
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
        return reply(
            405,
            "text/plain; charset=utf-8",
            NO_CACHE,
            "Método no permitido".into(),
        );
    }
    match path {
        "/" | "/index.html" => reply(200, HTML, NO_CACHE, page::render()),
        "/styles.css" => reply(200, "text/css; charset=utf-8", LONG_CACHE, CSS.into()),
        "/favicon.svg" => reply(200, "image/svg+xml", LONG_CACHE, FAVICON.into()),
        "/robots.txt" => reply(200, "text/plain; charset=utf-8", LONG_CACHE, ROBOTS.into()),
        _ => reply(404, HTML, NO_CACHE, page::not_found()),
    }
}

fn reply(status: u16, content_type: &'static str, cache: &'static str, body: String) -> Reply {
    Reply {
        status,
        content_type,
        cache,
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
    fn home_is_html_with_name_and_contact() {
        let r = route("GET", "/");
        assert_eq!(r.status, 200);
        assert_eq!(r.content_type, HTML);
        assert!(r.body.contains("Jhan Castrellón"));
        assert!(r.body.contains("mailto:contacto@jhancastrellon.com"));
    }

    #[test]
    fn footer_has_only_three_networks_and_rights() {
        let body = route("GET", "/").body;
        assert!(body.contains("facebook.com/jhancastrellon"));
        assert!(body.contains("x.com/jhancastrellon"));
        assert!(body.contains("instagram.com/jhancastrellon"));
        assert!(!body.contains("github.com"));
        assert!(!body.to_lowercase().contains("aviso legal"));
        assert!(body.contains("Todos los derechos reservados"));
    }

    #[test]
    fn page_has_history_and_quotes() {
        let body = route("GET", "/").body;
        assert!(body.contains("id=\"historia\""));
        assert_eq!(
            body.matches("class=\"quote\"").count(),
            content::QUOTES.len()
        );
    }

    #[test]
    fn assets_have_their_types() {
        assert_eq!(
            route("GET", "/styles.css").content_type,
            "text/css; charset=utf-8"
        );
        assert_eq!(route("GET", "/favicon.svg").content_type, "image/svg+xml");
    }

    #[test]
    fn unknown_path_is_404_and_post_is_405() {
        assert_eq!(route("GET", "/../etc/passwd").status, 404);
        assert_eq!(route("POST", "/").status, 405);
    }

    #[test]
    fn csp_forbids_scripts_and_framing() {
        let csp = SECURITY_HEADERS[0].1;
        assert!(csp.contains("default-src 'none'"));
        assert!(!csp.contains("script-src"));
        assert!(csp.contains("frame-ancestors 'none'"));
    }
}
