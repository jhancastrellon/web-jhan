//! Plantilla HTML. Todo texto de `content` pasa por `esc`.

use crate::content::{NAME, QUOTES, SOCIAL};

const YEAR: &str = "2026";
const DESCRIPTION: &str = "Página personal de Jhan Castrellón.";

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
        r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>{title}</title>
<meta name="description" content="{desc}">
<meta name="color-scheme" content="light dark">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Google+Sans:wght@400;500&amp;display=swap">
<link rel="stylesheet" href="/styles.css?v=3">
<script src="/theme.js?v=1"></script>
</head>"#,
        title = esc(title),
        desc = esc(DESCRIPTION),
    )
}

fn quotes() -> String {
    QUOTES
        .iter()
        .map(|q| {
            format!(
                r#"<figure class="quote"><blockquote>{}</blockquote><figcaption>{}</figcaption></figure>"#,
                esc(q.text),
                esc(q.author)
            )
        })
        .collect()
}

fn footer() -> String {
    let links: String = SOCIAL
        .iter()
        .map(|s| {
            format!(
                "<li><a href=\"{}\" rel=\"me noopener noreferrer\" target=\"_blank\">{}</a></li>",
                esc(s.url),
                esc(s.name)
            )
        })
        .collect();
    format!(
        r#"<footer class="foot">
  <ul class="social" aria-label="Redes sociales">{links}</ul>
  <div class="foot-row">
    <p>© {YEAR} {name}. Todos los derechos reservados.</p>
    <button id="theme" class="theme" type="button" aria-label="Cambiar a modo oscuro" hidden>
      <svg class="sun" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>
      <svg class="moon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z"/></svg>
    </button>
  </div>
</footer>"#,
        name = esc(NAME)
    )
}

pub fn render() -> String {
    format!(
        r#"{head}
<body>
<div class="shell">
<header><h1 class="name"><a href="/">{name}</a></h1></header>
<main>
  <section class="quotes" aria-label="Citas célebres"><div class="stage">{quotes}</div></section>
  <p class="contact">Si quieres escribirme, <a href="/correo">envíame un correo electrónico</a>. Se abrirá tu aplicación de correo con mi dirección lista.</p>
</main>
{footer}
</div>
</body>
</html>"#,
        head = head(NAME),
        name = esc(NAME),
        quotes = quotes(),
        footer = footer(),
    )
}

pub fn not_found() -> String {
    format!(
        r#"{head}
<body><div class="shell"><main class="missing"><h1>Esta página no existe</h1><p><a href="/">Volver al inicio</a></p></main>{footer}</div></body></html>"#,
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
}
