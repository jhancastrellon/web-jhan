//! Plantilla HTML. Todo texto de `content` pasa por `esc`.

use crate::content::{EMAIL, HISTORY, NAME, POSTS, QUOTES, SOCIAL, TAGLINE};

const YEAR: &str = "2026";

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
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Google+Sans:wght@400;500;700&amp;display=swap">
<link rel="stylesheet" href="/styles.css?v=1">
</head>"#,
        title = esc(title),
        desc = esc(TAGLINE),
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

fn history() -> String {
    HISTORY
        .iter()
        .map(|m| {
            format!(
                "<li><span class=\"when\">{}</span><h3>{}</h3><p>{}</p></li>",
                esc(m.year),
                esc(m.title),
                esc(m.text)
            )
        })
        .collect()
}

fn posts() -> String {
    POSTS
        .iter()
        .map(|p| {
            format!(
                "<li><article><time datetime=\"{}\">{}</time><h3>{}</h3><p>{}</p></article></li>",
                esc(p.date_iso),
                esc(p.date_label),
                esc(p.title),
                esc(p.summary)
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
        r#"<footer class="foot"><ul class="social" aria-label="Redes sociales">{links}</ul><p>© {YEAR} {name}. Todos los derechos reservados.</p></footer>"#,
        name = esc(NAME)
    )
}

pub fn render() -> String {
    format!(
        r##"{head}
<body>
<a class="skip" href="#contenido">Saltar al contenido</a>
<div class="shell">
<header class="profile">
  <span class="avatar" aria-hidden="true">JC</span>
  <h1 class="name">{name}</h1>
  <p class="tagline">{tagline}</p>
</header>
<main id="contenido">
  <section class="quotes" aria-label="Citas célebres"><div class="stage">{quotes}</div></section>
  <nav class="links" aria-label="Enlaces">
    <a class="link" href="#notas">Leer las notas</a>
    <a class="link" href="#historia">Conocer mi historia</a>
    <a class="link" href="mailto:{email}">Escribirme</a>
  </nav>
  <section id="notas" class="block" aria-labelledby="t-notas"><h2 id="t-notas">Notas recientes</h2><ol class="posts">{posts}</ol></section>
  <section id="historia" class="block" aria-labelledby="t-historia"><h2 id="t-historia">Historia</h2><ol class="history">{history}</ol></section>
  <section id="contacto" class="block" aria-labelledby="t-contacto"><h2 id="t-contacto">Contacto</h2><p class="lead">¿Quieres conversar? Escríbeme.</p><a class="mail" href="mailto:{email}">{email}</a></section>
</main>
{footer}
</div>
</body>
</html>"##,
        head = head(NAME),
        name = esc(NAME),
        tagline = esc(TAGLINE),
        quotes = quotes(),
        posts = posts(),
        history = history(),
        email = esc(EMAIL),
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
