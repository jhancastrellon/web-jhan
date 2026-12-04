// Tema claro/oscuro. Se carga en <head> para aplicar la preferencia guardada antes de pintar.
(() => {
  const KEY = "theme";
  const root = document.documentElement;
  const systemDark = matchMedia("(prefers-color-scheme: dark)");

  const read = () => {
    try { return localStorage.getItem(KEY); } catch { return null; }
  };
  const current = () => read() ?? (systemDark.matches ? "dark" : "light");

  const apply = (theme) => {
    root.dataset.theme = theme;
    const btn = document.getElementById("theme");
    if (btn) {
      const next = theme === "dark" ? "claro" : "oscuro";
      btn.setAttribute("aria-label", `Cambiar a modo ${next}`);
      btn.title = `Modo ${next}`;
    }
  };

  apply(current());

  document.addEventListener("DOMContentLoaded", () => {
    const btn = document.getElementById("theme");
    if (!btn) return;
    btn.hidden = false;
    apply(current());
    btn.addEventListener("click", () => {
      const next = current() === "dark" ? "light" : "dark";
      try { localStorage.setItem(KEY, next); } catch { /* modo privado: solo esta visita */ }
      apply(next);
    });
  });

  systemDark.addEventListener("change", () => { if (!read()) apply(current()); });
})();
