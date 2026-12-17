//! Plantilla HTML. Todo texto de `content` pasa por `esc`.

use crate::content::{HANDLE, NAME, SOCIAL};

const YEAR: &str = "2026";
const DESCRIPTION: &str =
    "Página personal de Jhan Castrellón: encuentra sus redes sociales y escríbele un correo.";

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
<meta property="og:type" content="website">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta name="twitter:card" content="summary">
<meta name="theme-color" content="#f8fafc" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#000000" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Google+Sans:wght@400;500;700&amp;display=swap">
<link rel="stylesheet" href="/styles.css?v=18">
</head>"##,
        title = esc(title),
        desc = esc(DESCRIPTION),
    )
}

/// Flecha de salida compartida por todas las tarjetas.
const GO: &str = r#"<svg class="go" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 17 17 7M8.5 7H17v8.5"/></svg>"#;

fn socials() -> String {
    SOCIAL
        .iter()
        .map(|s| {
            format!(
                "<li><a class=\"social-link\" data-red=\"{slug}\" href=\"{url}\" rel=\"me noopener noreferrer\" target=\"_blank\"><span class=\"ico\"><svg viewBox=\"0 0 24 24\" aria-hidden=\"true\">{icon}</svg></span><span class=\"lbl\">{name}<span class=\"visually-hidden\"> (se abre en una pestaña nueva)</span></span>{GO}</a></li>",
                url = esc(s.url),
                name = esc(s.name),
                slug = esc(s.slug),
                icon = s.icon
            )
        })
        .collect()
}

fn footer() -> String {
    format!(r#"<footer class="foot"><p>© {YEAR} {name}. Todos los derechos reservados.</p></footer>"#, name = esc(NAME))
}

pub fn render() -> String {
    format!(
        r#"{head}
<body>
<div class="sky" aria-hidden="true"></div>
<div class="shell">
<main>
  <header class="hero">
    <h1 class="name">{name}</h1>
    <p class="handle">{handle}</p>
    <p class="lead">Encuéntrame en redes sociales o escríbeme un correo.</p>
  </header>
  <nav class="links" aria-label="Enlaces">
    <ul class="stack">
      <li><a class="mail" href="/correo"><span class="ico"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3.5 6.5 8.5 6.5 8.5-6.5"/></svg></span><span class="lbl">Enviar un correo</span>{go}</a></li>
      {socials}
    </ul>
  </nav>
</main>
{footer}
</div>
</body>
</html>"#,
        head = head(NAME),
        name = esc(NAME),
        handle = esc(HANDLE),
        go = GO,
        socials = socials(),
        footer = footer(),
    )
}

pub fn not_found() -> String {
    format!(
        r#"{head}
<body><div class="sky" aria-hidden="true"></div><div class="shell"><main class="missing"><h1>No encontramos esta página</h1><p>La dirección no existe o cambió de lugar.</p><a class="mail" href="/">Volver al inicio</a></main>{footer}</div></body></html>"#,
        head = head("Página no encontrada"),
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
    fn not_found_links_home() {
        assert!(not_found().contains("href=\"/\""));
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
    fn contact_is_a_mail_link_with_envelope() {
        let body = render();
        assert!(body.contains("class=\"mail\" href=\"/correo\""));
        assert!(body.contains("Enviar un correo"));
    }
}
