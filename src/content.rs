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
}

pub const NAME: &str = "Jhan Castrellón";
/// Solo se usa en la redirección de `/correo`; nunca se imprime en el HTML.
pub const EMAIL: &str = "contacto@jhancastrellon.com";

pub const QUOTES: [Quote; 12] = [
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
];

pub const SOCIAL: [Social; 3] = [
    Social {
        name: "Instagram",
        url: "https://www.instagram.com/jhancastrellon",
    },
    Social {
        name: "X",
        url: "https://x.com/jhancastrellon",
    },
    Social {
        name: "Facebook",
        url: "https://www.facebook.com/jhancastrellon",
    },
];
