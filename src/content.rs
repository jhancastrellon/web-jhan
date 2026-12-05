//! Contenido editable del sitio. Cambia los textos aquí; la plantilla los escapa.
//! Cada cita lleva su fuente verificable: no se incluyen atribuciones apócrifas.

pub struct Quote {
    pub text: &'static str,
    pub author: &'static str,
    pub source: &'static str,
}

pub struct Social {
    pub name: &'static str,
    pub url: &'static str,
    /// Contenido SVG propio (constante, no proviene de usuarios).
    pub icon: &'static str,
}

pub const NAME: &str = "Jhan Castrellón";
/// Solo se usa en la redirección de `/correo`; nunca se imprime en el HTML.
pub const EMAIL: &str = "contacto@jhancastrellon.com";

pub const QUOTES: [Quote; 30] = [
    Quote {
        text: "Caminante, no hay camino, se hace camino al andar.",
        author: "Antonio Machado",
        source: "Campos de Castilla, 1912",
    },
    Quote {
        text: "Lo esencial es invisible a los ojos.",
        author: "Antoine de Saint-Exupéry",
        source: "El principito, 1943",
    },
    Quote {
        text: "Yo soy yo y mi circunstancia.",
        author: "José Ortega y Gasset",
        source: "Meditaciones del Quijote, 1914",
    },
    Quote {
        text: "La vida no es la que uno vivió, sino la que uno recuerda y cómo la recuerda para contarla.",
        author: "Gabriel García Márquez",
        source: "Vivir para contarla, 2002",
    },
    Quote {
        text: "El que lee mucho y anda mucho, ve mucho y sabe mucho.",
        author: "Miguel de Cervantes",
        source: "Don Quijote de la Mancha, II, 1615",
    },
    Quote {
        text: "Yo, que me figuraba el Paraíso bajo la especie de una biblioteca.",
        author: "Jorge Luis Borges",
        source: "Poema de los dones, 1960",
    },
    Quote {
        text: "Toda la vida es sueño, y los sueños, sueños son.",
        author: "Pedro Calderón de la Barca",
        source: "La vida es sueño, 1635",
    },
    Quote {
        text: "Pienso, luego existo.",
        author: "René Descartes",
        source: "Discurso del método, 1637",
    },
    Quote {
        text: "Una vida sin examen no merece ser vivida.",
        author: "Sócrates",
        source: "Platón, Apología, 38a",
    },
    Quote {
        text: "Mientras se aplaza, la vida pasa.",
        author: "Séneca",
        source: "Cartas a Lucilio, I",
    },
    Quote {
        text: "Si he visto más lejos, es por estar sobre hombros de gigantes.",
        author: "Isaac Newton",
        source: "Carta a Robert Hooke, 1675",
    },
    Quote {
        text: "La imaginación es más importante que el conocimiento.",
        author: "Albert Einstein",
        source: "The Saturday Evening Post, 1929",
    },
    Quote {
        text: "Sin música, la vida sería un error.",
        author: "Friedrich Nietzsche",
        source: "El ocaso de los ídolos, 1889",
    },
    Quote {
        text: "Quien tiene un porqué para vivir soporta casi cualquier cómo.",
        author: "Friedrich Nietzsche",
        source: "El ocaso de los ídolos, 1889",
    },
    Quote {
        text: "Dime con quién andas, decirte he quién eres.",
        author: "Miguel de Cervantes",
        source: "Don Quijote de la Mancha, II, 1615",
    },
    Quote {
        text: "Ser o no ser, esa es la cuestión.",
        author: "William Shakespeare",
        source: "Hamlet, 1603",
    },
    Quote {
        text: "Ningún hombre es una isla, completo en sí mismo.",
        author: "John Donne",
        source: "Devociones, Meditación XVII, 1624",
    },
    Quote {
        text: "Conócete a ti mismo.",
        author: "Templo de Apolo en Delfos",
        source: "Inscripción del pronaos, citada por Platón",
    },
    Quote {
        text: "Es un pequeño paso para un hombre, pero un gran salto para la humanidad.",
        author: "Neil Armstrong",
        source: "Apolo 11, 1969",
    },
    Quote {
        text: "Houston, aquí Base Tranquilidad. El Eagle ha aterrizado.",
        author: "Neil Armstrong",
        source: "Apolo 11, 1969",
    },
    Quote {
        text: "¡Vámonos!",
        author: "Yuri Gagarin",
        source: "Vostok 1, 1961",
    },
    Quote {
        text: "La Tierra es la cuna de la humanidad, pero no se puede vivir en la cuna para siempre.",
        author: "Konstantín Tsiolkovski",
        source: "Carta, 1911",
    },
    Quote {
        text: "Elegimos ir a la Luna no porque sea fácil, sino porque es difícil.",
        author: "John F. Kennedy",
        source: "Discurso en la Universidad Rice, 1962",
    },
    Quote {
        text: "Estamos hechos de materia estelar.",
        author: "Carl Sagan",
        source: "Cosmos, 1980",
    },
    Quote {
        text: "Somos una forma en que el cosmos se conoce a sí mismo.",
        author: "Carl Sagan",
        source: "Cosmos, 1980",
    },
    Quote {
        text: "Mira otra vez ese punto. Eso es aquí. Eso es nuestro hogar.",
        author: "Carl Sagan",
        source: "Un punto azul pálido, 1994",
    },
    Quote {
        text: "Mira hacia las estrellas y no hacia tus pies.",
        author: "Stephen Hawking",
        source: "Juegos Paralímpicos de Londres, 2012",
    },
    Quote {
        text: "Dos cosas llenan el ánimo de admiración: el cielo estrellado sobre mí y la ley moral en mí.",
        author: "Immanuel Kant",
        source: "Crítica de la razón práctica, 1788",
    },
    Quote {
        text: "El silencio eterno de estos espacios infinitos me espanta.",
        author: "Blaise Pascal",
        source: "Pensamientos, 1670",
    },
    Quote {
        text: "Hoy es siempre todavía.",
        author: "Antonio Machado",
        source: "Nuevas canciones, 1924",
    },
];

/// Orden fijo: X, Instagram, Facebook, Threads.
pub const SOCIAL: [Social; 4] = [
    Social {
        name: "X",
        url: "https://x.com/jhancastrellon",
        icon: r#"<path d="M17.8 3h3.1l-6.8 7.7L22 21h-6.3l-4.9-6.4L5.2 21H2.1l7.2-8.3L1.7 3h6.4l4.4 5.9L17.8 3Zm-1.1 16.2h1.7L7.4 4.7H5.6l11.1 14.5Z"/>"#,
    },
    Social {
        name: "Instagram",
        url: "https://www.instagram.com/jhancastrellon",
        icon: r#"<rect x="3" y="3" width="18" height="18" rx="5" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="17.5" cy="6.5" r="1.2"/>"#,
    },
    Social {
        name: "Facebook",
        url: "https://www.facebook.com/jhancastrellon",
        icon: r#"<path d="M14 8h3V4h-3c-2.8 0-4.5 1.8-4.5 4.6V11H7v4h2.5v7h4v-7H16l.5-4h-3V8.8c0-.5.3-.8.5-.8Z"/>"#,
    },
    Social {
        name: "Threads",
        url: "https://www.threads.com/@jhancastrellon",
        icon: r#"<path d="M16.9 11.1c-.1 0-.2-.1-.3-.1-.2-3-1.8-4.7-4.6-4.7-1.7 0-3 .7-3.9 2l1.6 1.1c.6-1 1.6-1.2 2.3-1.2 1 0 1.7.3 2.2.8.3.4.5.9.6 1.6-.8-.1-1.6-.2-2.5-.1-2.5.1-4.1 1.6-4 3.6.1 1 .6 1.9 1.4 2.4.7.5 1.6.7 2.6.6 1.3-.1 2.3-.6 3-1.5.5-.7.9-1.6 1-2.7.6.4 1.1.8 1.4 1.4.5 1.1.5 2.8-.9 4.2-1.2 1.2-2.7 1.8-5 1.8-2.5 0-4.4-.8-5.6-2.4-1.2-1.4-1.8-3.5-1.8-6.2s.6-4.8 1.8-6.2C6.9 4.8 8.8 4 11.3 4c2.5 0 4.5.8 5.8 2.4.6.8 1.1 1.8 1.5 2.9l1.9-.5c-.4-1.4-1-2.6-1.9-3.6C17 3.1 14.5 2 11.3 2 8.1 2 5.6 3.1 4 5.1 2.5 6.9 1.8 9.4 1.8 12.5s.7 5.6 2.2 7.4c1.6 2 4.1 3.1 7.3 3.1 2.8 0 4.8-.7 6.4-2.4 2.1-2.1 2.1-4.8 1.4-6.4-.5-1.2-1.5-2.2-2.9-2.9Zm-5.2 5c-1 .1-2.1-.4-2.1-1.4 0-.7.5-1.6 2.3-1.7h.6c.7 0 1.3.1 1.8.2-.2 2.4-1.4 2.8-2.6 2.9Z"/>"#,
    },
];
