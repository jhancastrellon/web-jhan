//! Contenido editable del sitio. Cambia los textos aquí; la plantilla los escapa.

pub struct Quote {
    pub text: &'static str,
    pub author: &'static str,
}

pub struct Milestone {
    pub year: &'static str,
    pub title: &'static str,
    pub text: &'static str,
}

pub struct Post {
    pub date_iso: &'static str,
    pub date_label: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub struct Social {
    pub name: &'static str,
    pub url: &'static str,
}

pub const NAME: &str = "Jhan Castrellón";
pub const TAGLINE: &str = "Notas sobre lo que aprendo, construyo y pienso.";
pub const EMAIL: &str = "contacto@jhancastrellon.com";

pub const QUOTES: [Quote; 6] = [
    Quote {
        text: "La simplicidad es la máxima sofisticación.",
        author: "Leonardo da Vinci",
    },
    Quote {
        text: "Sé el cambio que quieres ver en el mundo.",
        author: "Mahatma Gandhi",
    },
    Quote {
        text: "La imaginación es más importante que el conocimiento.",
        author: "Albert Einstein",
    },
    Quote {
        text: "Caminante, no hay camino, se hace camino al andar.",
        author: "Antonio Machado",
    },
    Quote {
        text: "Solo sé que no sé nada.",
        author: "Sócrates",
    },
    Quote {
        text: "Lo esencial es invisible a los ojos.",
        author: "Antoine de Saint-Exupéry",
    },
];

pub const HISTORY: [Milestone; 3] = [
    Milestone {
        year: "Los inicios",
        title: "La curiosidad",
        text: "Todo empezó con preguntas: cómo funcionan las cosas y cómo hacerlas mejor.",
    },
    Milestone {
        year: "El camino",
        title: "Aprender haciendo",
        text: "Proyectos, errores y aciertos que fueron dando forma a una manera de trabajar.",
    },
    Milestone {
        year: "Hoy",
        title: "Este espacio",
        text: "Un lugar para escribir con calma y compartir lo que vale la pena contar.",
    },
];

pub const POSTS: [Post; 3] = [
    Post {
        date_iso: "2026-12-04",
        date_label: "4 de diciembre de 2026",
        title: "Bienvenida",
        summary: "Por qué abro este blog y qué vas a encontrar aquí.",
    },
    Post {
        date_iso: "2026-11-20",
        date_label: "20 de noviembre de 2026",
        title: "Hacer menos, pero mejor",
        summary: "Sobre la sencillez como forma de pensar y de construir.",
    },
    Post {
        date_iso: "2026-11-02",
        date_label: "2 de noviembre de 2026",
        title: "Lo que me enseñó empezar de cero",
        summary: "Notas de un comienzo, sin atajos.",
    },
];

pub const SOCIAL: [Social; 3] = [
    Social {
        name: "Facebook",
        url: "https://www.facebook.com/jhancastrellon",
    },
    Social {
        name: "X",
        url: "https://x.com/jhancastrellon",
    },
    Social {
        name: "Instagram",
        url: "https://www.instagram.com/jhancastrellon",
    },
];
