//! Contenido editable del sitio. Cambia los textos aquí; la plantilla los escapa.

pub struct Quote {
    pub text: &'static str,
    pub author: &'static str,
}

pub struct Social {
    pub name: &'static str,
    pub url: &'static str,
}

pub const NAME: &str = "Jhan Castrellón";
/// Solo se usa en la redirección de `/correo`; nunca se imprime en el HTML.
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
