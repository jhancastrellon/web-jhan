// Se carga en <head>: aplica el tema guardado antes de pintar y, al cargar el DOM,
// activa el botón de tema. Sin JS el tema sigue al sistema.
(() => {
  const root = document.documentElement;
  root.classList.add("js");

  // El <meta name="color-scheme"> manda ("light dark" = sistema); el CSS lo refleja con :has().
  // Solo se guarda un valor cuando difiere del sistema, para no fijar el tema contra el SO sin querer.
  const KEY = "color-scheme";
  const meta = document.querySelector('meta[name="color-scheme"]');
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const system = () => (systemDark.matches ? "dark" : "light");
  const read = () => { try { return localStorage.getItem(KEY); } catch { return null; } };
  const stored = () => { const v = read(); return v === "light" || v === "dark" ? v : null; };
  const rendered = () => stored() ?? system();

  const applyTheme = (override) => {
    const pinned = override === undefined ? stored() : override;
    if (meta) meta.content = pinned ?? "light dark";
    const theme = pinned ?? system();
    root.dataset.theme = theme;
    const btn = document.getElementById("theme");
    if (!btn) return;
    const next = theme === "dark" ? "claro" : "oscuro";
    btn.setAttribute("aria-label", `Cambiar a modo ${next}`);
    btn.title = `Modo ${next}`;
  };
  applyTheme();
  systemDark.addEventListener("change", () => applyTheme());
  addEventListener("storage", (e) => { if (e.key === KEY || e.key === null) applyTheme(); });

  const toggleTheme = () => {
    const target = rendered() === "dark" ? "light" : "dark";
    // Solo se comprueba al guardar: si coincide con el sistema se deshace el ajuste.
    const pinned = target === system() ? null : target;
    try {
      if (pinned) localStorage.setItem(KEY, pinned);
      else localStorage.removeItem(KEY);
    } catch { /* datos del sitio bloqueados: vale solo para esta visita */ }
    applyTheme(pinned);
  };

  document.addEventListener("DOMContentLoaded", () => {
    const btn = document.getElementById("theme");
    if (!btn) return;
    btn.hidden = false;
    applyTheme();
    btn.addEventListener("click", toggleTheme);
  });
})();
