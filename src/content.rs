//! Contenido editable del sitio. Cambia los textos aquí; la plantilla los escapa.
//!
//! La presentación de «Acerca de» (INTRO) va en párrafos; bajo la foto solo se muestran el nombre y el país.

pub struct Social {
    pub name: &'static str,
    /// Identificador estable de la red (útil para estilos y pruebas).
    pub slug: &'static str,
    pub url: &'static str,
    /// Contenido SVG propio (constante, no proviene de usuarios).
    pub icon: &'static str,
}

pub const NAME: &str = "Jhan Castrellón";
/// Usuario común a todas las redes; solo se usa en los metadatos.
pub const HANDLE: &str = "@jhancastrellon";
/// Solo se usa en la redirección de `/correo`; nunca se imprime en el HTML.
pub const EMAIL: &str = "contacto@jhancastrellon.com";

pub const PLACE: &str = "Colombia";

/// Presentación: un párrafo por elemento.
pub const INTRO: [&str; 3] = [
    "Bienvenidos. Mi trabajo une la administración de empresas con la seguridad electrónica, la privacidad digital y conocimientos de ciberseguridad.",
    "Me dedico al análisis inteligente de datos, al riesgo territorial y a la investigación con fuentes abiertas. Cruzo datos y analizo la información para entender dónde se concentra el riesgo y por qué; cada cifra que publico se puede rastrear hasta su fuente.",
    "También trabajo en monitoreo inteligente: asesoro en riesgos de seguridad y desarrollo herramientas para centrales de operaciones.",
];

/// Orden fijo: X, Instagram, Facebook, Threads.
pub const SOCIAL: [Social; 4] = [
    Social {
        name: "X",
        slug: "x",
        url: "https://x.com/jhancastrellon",
        icon: r#"<path d="M17.8 3h3.1l-6.8 7.7L22 21h-6.3l-4.9-6.4L5.2 21H2.1l7.2-8.3L1.7 3h6.4l4.4 5.9L17.8 3Zm-1.1 16.2h1.7L7.4 4.7H5.6l11.1 14.5Z"/>"#,
    },
    Social {
        name: "Instagram",
        slug: "instagram",
        url: "https://www.instagram.com/jhancastrellon",
        icon: r#"<rect x="3" y="3" width="18" height="18" rx="5" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="17.5" cy="6.5" r="1.2"/>"#,
    },
    Social {
        name: "Facebook",
        slug: "facebook",
        url: "https://www.facebook.com/jhancastrellon",
        icon: r#"<path d="M14 8h3V4h-3c-2.8 0-4.5 1.8-4.5 4.6V11H7v4h2.5v7h4v-7H16l.5-4h-3V8.8c0-.5.3-.8.5-.8Z"/>"#,
    },
    Social {
        name: "Threads",
        slug: "threads",
        url: "https://www.threads.com/@jhancastrellon",
        icon: r#"<path d="M16.9 11.1c-.1 0-.2-.1-.3-.1-.2-3-1.8-4.7-4.6-4.7-1.7 0-3 .7-3.9 2l1.6 1.1c.6-1 1.6-1.2 2.3-1.2 1 0 1.7.3 2.2.8.3.4.5.9.6 1.6-.8-.1-1.6-.2-2.5-.1-2.5.1-4.1 1.6-4 3.6.1 1 .6 1.9 1.4 2.4.7.5 1.6.7 2.6.6 1.3-.1 2.3-.6 3-1.5.5-.7.9-1.6 1-2.7.6.4 1.1.8 1.4 1.4.5 1.1.5 2.8-.9 4.2-1.2 1.2-2.7 1.8-5 1.8-2.5 0-4.4-.8-5.6-2.4-1.2-1.4-1.8-3.5-1.8-6.2s.6-4.8 1.8-6.2C6.9 4.8 8.8 4 11.3 4c2.5 0 4.5.8 5.8 2.4.6.8 1.1 1.8 1.5 2.9l1.9-.5c-.4-1.4-1-2.6-1.9-3.6C17 3.1 14.5 2 11.3 2 8.1 2 5.6 3.1 4 5.1 2.5 6.9 1.8 9.4 1.8 12.5s.7 5.6 2.2 7.4c1.6 2 4.1 3.1 7.3 3.1 2.8 0 4.8-.7 6.4-2.4 2.1-2.1 2.1-4.8 1.4-6.4-.5-1.2-1.5-2.2-2.9-2.9Zm-5.2 5c-1 .1-2.1-.4-2.1-1.4 0-.7.5-1.6 2.3-1.7h.6c.7 0 1.3.1 1.8.2-.2 2.4-1.4 2.8-2.6 2.9Z"/>"#,
    },
];
