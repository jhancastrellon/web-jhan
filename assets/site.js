// Se carga en <head>: aplica el tema guardado antes de pintar y, al cargar el DOM,
// activa el botón de tema y el relevo de frases. Sin JS se ve la primera frase.
(() => {
  const root = document.documentElement;
  root.classList.add("js");

  // Tema claro/oscuro
  const KEY = "theme";
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const read = () => { try { return localStorage.getItem(KEY); } catch { return null; } };
  const current = () => read() ?? (systemDark.matches ? "dark" : "light");
  const applyTheme = (theme) => {
    root.dataset.theme = theme;
    const btn = document.getElementById("theme");
    if (!btn) return;
    const next = theme === "dark" ? "claro" : "oscuro";
    btn.setAttribute("aria-label", `Cambiar a modo ${next}`);
    btn.title = `Modo ${next}`;
  };
  applyTheme(current());
  systemDark.addEventListener("change", () => { if (!read()) applyTheme(current()); });

  // Frases: una a la vez, avanzan solas, se pausan al pasar el puntero o enfocar
  const INTERVAL = 8000;
  const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)");

  const setupQuotes = () => {
    const quotes = [...document.querySelectorAll(".quote")];
    const nav = document.querySelector(".quote-nav");
    if (quotes.length < 2 || !nav) return;
    const count = nav.querySelector(".count b");
    const section = nav.closest(".quotes");
    let index = Math.floor(Math.random() * quotes.length);
    let timer = 0;

    const show = (i) => {
      index = (i + quotes.length) % quotes.length;
      quotes.forEach((q, n) => q.classList.toggle("is-active", n === index));
      count.textContent = String(index + 1).padStart(2, "0");
    };
    const stop = () => clearInterval(timer);
    const start = () => {
      stop();
      if (!reduceMotion.matches) timer = setInterval(() => show(index + 1), INTERVAL);
    };

    nav.hidden = false;
    show(index);
    start();
    nav.querySelector(".next").addEventListener("click", () => { show(index + 1); start(); });
    section.addEventListener("pointerenter", stop);
    section.addEventListener("pointerleave", start);
    section.addEventListener("focusin", stop);
    section.addEventListener("focusout", start);
    document.addEventListener("visibilitychange", () => (document.hidden ? stop() : start()));
  };

  document.addEventListener("DOMContentLoaded", () => {
    const btn = document.getElementById("theme");
    if (btn) {
      btn.hidden = false;
      applyTheme(current());
      btn.addEventListener("click", () => {
        const next = current() === "dark" ? "light" : "dark";
        try { localStorage.setItem(KEY, next); } catch { /* modo privado: solo esta visita */ }
        applyTheme(next);
      });
    }
    setupQuotes();
  });
})();
