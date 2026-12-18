/* Mapa de Colombia: añade los 1.122 municipios, zoom por departamento y búsqueda al SVG que el servidor
   ya dibuja con los 33 departamentos. Único JavaScript del sitio. Cumple la CSP: sin estilos en línea,
   sin eval, solo lee /municipios.json del mismo origen. */
(() => {
  'use strict';

  const svg = document.querySelector('.mapa-svg');
  if (!svg) return;

  const NS = 'http://www.w3.org/2000/svg';
  const fig = svg.closest('.mapa');
  const hover = fig.querySelector('.mapa-hover');
  const lienzo = svg.parentElement;
  const estado = fig.querySelector('.mapa-estado');
  const controles = fig.querySelector('.mapa-controles');
  const deptG = svg.querySelector('.deptos');
  const deptPaths = [...deptG.querySelectorAll('.depto')];
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');
  const n = new Intl.NumberFormat('es-CO');

  const base = svg.getAttribute('viewBox').split(/\s+/).map(Number);
  const aspect = base[2] / base[3];
  let view = base.slice();
  let raf = 0;

  const HINT = 'Pasa el cursor por un municipio; toca o haz clic para acercarte a su departamento.';

  const setView = (v) => svg.setAttribute('viewBox', v.map((x) => x.toFixed(1)).join(' '));

  function zoomTo(to) {
    cancelAnimationFrame(raf);
    const from = view.slice();
    if (reduce.matches) { view = to; setView(view); return; }
    const t0 = performance.now();
    const D = 650;
    const step = (t) => {
      const k = Math.min(1, (t - t0) / D);
      const e = 1 - Math.pow(1 - k, 4); // ease-out exponencial
      view = from.map((a, i) => a + (to[i] - a) * e);
      setView(view);
      if (k < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  }

  // Caja de zoom con la proporción del mapa completo y un margen del 12 %
  function boxFor(el) {
    const b = el.getBBox();
    let w = b.width * 1.12, h = b.height * 1.12;
    if (w / h > aspect) h = w / aspect; else w = h * aspect;
    return [b.x + b.width / 2 - w / 2, b.y + b.height / 2 - h / 2, w, h];
  }

  fetch('/municipios.json?v=3', { credentials: 'omit' })
    .then((r) => { if (!r.ok) throw new Error(r.status); return r.json(); })
    .then(init)
    .catch(() => { estado.textContent = 'No se pudo cargar el detalle municipal; se muestran los departamentos.'; });

  function init(data) {
    const { deps, m } = data;
    if (deps.length !== deptPaths.length) { estado.textContent = 'Los datos del mapa no coinciden.'; return; }

    // Capa de municipios, debajo de los contornos departamentales
    const g = document.createElementNS(NS, 'g');
    g.setAttribute('class', 'munis');
    g.setAttribute('fill-rule', 'evenodd');
    const porDepto = deps.map(() => []);
    const frag = document.createDocumentFragment();
    m.forEach(([, di, d], i) => {
      const p = document.createElementNS(NS, 'path');
      p.setAttribute('class', 'muni');
      p.setAttribute('d', d);
      p.setAttribute('data-i', String(i));
      porDepto[di].push(p);
      frag.appendChild(p);
    });
    g.appendChild(frag);
    svg.insertBefore(g, deptG);
    svg.classList.add('con-munis');
    // Los departamentos pasan a ser solo contorno; el nombre del municipio lo muestra el tooltip
    deptPaths.forEach((p) => { const t = p.querySelector('title'); if (t) t.remove(); });

    let sel = -1;
    let foco = null;
    const resumen = `${n.format(m.length)} unidades municipales en ${deps.length} departamentos.`;
    estado.textContent = resumen;
    hover.textContent = HINT;

    // Controles accesibles por teclado
    const mk = (tag, attrs, text) => {
      const el = document.createElement(tag);
      for (const k in attrs) el.setAttribute(k, attrs[k]);
      if (text) el.textContent = text;
      return el;
    };
    const campo = (labelText, control) => {
      const w = mk('label', { class: 'campo' });
      w.appendChild(mk('span', {}, labelText));
      w.appendChild(control);
      return w;
    };
    const selDepto = mk('select', { id: 'mapa-depto' });
    selDepto.appendChild(mk('option', { value: '' }, 'Todo el país'));
    deps.forEach((d, i) => selDepto.appendChild(mk('option', { value: String(i) }, d)));
    const buscar = mk('input', { id: 'mapa-buscar', type: 'search', list: 'mapa-lista', autocomplete: 'off', placeholder: 'Escribe un municipio' });
    const lista = mk('datalist', { id: 'mapa-lista' });
    const porTexto = new Map();
    m.forEach(([name, di], i) => {
      const txt = `${name} (${deps[di]})`;
      porTexto.set(txt.toLowerCase(), i);
      lista.appendChild(mk('option', { value: txt }));
    });
    const volver = mk('button', { type: 'button', class: 'volver' }, 'Ver todo el país');
    volver.hidden = true;

    controles.append(campo('Departamento', selDepto), campo('Buscar municipio', buscar), lista, volver);
    controles.hidden = false;

    function seleccionar(di, muniEl) {
      if (sel >= 0) porDepto[sel].forEach((p) => p.classList.remove('on'));
      if (foco) foco.classList.remove('foco');
      sel = di;
      foco = muniEl || null;
      svg.classList.toggle('sel', di >= 0);
      if (di >= 0) {
        porDepto[di].forEach((p) => p.classList.add('on'));
        if (foco) foco.classList.add('foco');
        zoomTo(boxFor(deptPaths[di]));
        const nm = muniEl ? `${m[+muniEl.getAttribute('data-i')][0]}, ` : '';
        const cuenta = porDepto[di].length;
        estado.textContent = `${nm}${deps[di]}: ${n.format(cuenta)} ${cuenta === 1 ? 'unidad municipal' : 'unidades municipales'}.`;
      } else {
        zoomTo(base.slice());
        estado.textContent = resumen;
      }
      selDepto.value = di >= 0 ? String(di) : '';
      volver.hidden = di < 0;
    }

    selDepto.addEventListener('change', () => seleccionar(selDepto.value === '' ? -1 : +selDepto.value, null));
    volver.addEventListener('click', () => seleccionar(-1, null));
    buscar.addEventListener('input', () => {
      const i = porTexto.get(buscar.value.trim().toLowerCase());
      if (i === undefined) return;
      const el = porDepto[m[i][1]].find((p) => +p.getAttribute('data-i') === i);
      seleccionar(m[i][1], el);
    });
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && sel >= 0) seleccionar(-1, null); });

    // Puntero: delegación de eventos sobre el SVG
    // Tooltip que sigue al cursor, con el municipio y su departamento
    const tip = mk('div', { class: 'mapa-tip', 'aria-hidden': 'true', hidden: '' });
    const tipNombre = mk('strong');
    const tipDepto = mk('span');
    tip.append(tipNombre, tipDepto);
    lienzo.appendChild(tip);

    const colocar = (e) => {
      const r = lienzo.getBoundingClientRect();
      const x = e.clientX - r.left;
      const y = e.clientY - r.top;
      const w = tip.offsetWidth;
      const h = tip.offsetHeight;
      const izq = x + 16 + w > r.width ? x - 16 - w : x + 16; // se voltea si se sale por la derecha
      const arr = y - 14 - h < 0 ? y + 18 : y - 14 - h;       // por encima del cursor, salvo en el borde superior
      tip.style.translate = `${Math.max(0, izq)}px ${arr}px`;
    };
    svg.addEventListener('pointermove', (e) => {
      const p = e.target.closest ? e.target.closest('.muni') : null;
      if (!p) { tip.hidden = true; return; }
      const [name, di] = m[+p.getAttribute('data-i')];
      if (tipNombre.textContent !== name || tipDepto.textContent !== deps[di]) {
        tipNombre.textContent = name;
        tipDepto.textContent = deps[di];
      }
      tip.hidden = false;
      colocar(e);
    });
    svg.addEventListener('pointerleave', () => { tip.hidden = true; });
    svg.addEventListener('click', (e) => {
      const p = e.target.closest ? e.target.closest('.muni') : null;
      if (!p) return;
      seleccionar(m[+p.getAttribute('data-i')][1], p);
    });
  }
})();
