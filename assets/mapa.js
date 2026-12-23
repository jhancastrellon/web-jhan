/* JavaScript del sitio (el servidor es Rust; esto solo corre en el navegador). Cumple la CSP: sin eval.
   1. Cambio de tema: una silueta de Colombia crece desde el botón y descubre el tema nuevo (View Transitions).
      Sin esa API, o con movimiento reducido, la casilla cambia sola, como sin JavaScript.
   2. Mapa «Te presento mi país»: MapLibre GL JS (autoalojado en /mapa/) sobre teselas de OpenFreeMap
      (datos de OpenStreetMap), relieve de Terrain Tiles y, a elección, imagen satelital EOxCloudless.
      Encima van los 33 departamentos y los 1.122 municipios de /municipios.json; los filtros y el clic
      acercan hasta las calles. Sin WebGL, o si MapLibre no carga, queda el SVG que dibuja el servidor. */
(() => {
  'use strict';

  const raiz = document.documentElement;
  const tema = document.getElementById('tema');
  const quieto = matchMedia('(prefers-reduced-motion: reduce)');
  const avisarTema = () => document.dispatchEvent(new Event('tema'));
  if (tema) {
    tema.addEventListener('change', avisarTema);
    if (document.startViewTransition) {
      tema.addEventListener('click', (e) => {
        if (quieto.matches) return;
        e.preventDefault();
        const r = tema.closest('.tema').getBoundingClientRect();
        raiz.style.setProperty('--vt-x', `${r.left + r.width / 2}px`);
        raiz.style.setProperty('--vt-y', `${r.top + r.height / 2}px`);
        raiz.classList.add('vt');
        const t = document.startViewTransition(() => { tema.checked = !tema.checked; avisarTema(); });
        t.finished.finally(() => raiz.classList.remove('vt'));
      });
    }
  }
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', avisarTema);

  const svg = document.querySelector('.mapa-svg');
  if (!svg) return;
  const fig = svg.closest('.mapa');
  const lienzo = svg.parentElement;
  const estado = fig.querySelector('.mapa-estado');
  const controles = fig.querySelector('.mapa-controles');
  const deptPaths = [...svg.querySelectorAll('.depto')];
  const n = new Intl.NumberFormat('es-CO');

  // Los trazos del servidor están en píxeles Web Mercator (mundo de 65.536 px) con este origen.
  const MUNDO = 65536, OX = 18314, OY = 30417.6;
  const aLonLat = (x, y) => [
    (x + OX) / MUNDO * 360 - 180,
    Math.atan(Math.sinh(Math.PI * (1 - 2 * (y + OY) / MUNDO))) * 180 / Math.PI,
  ];
  // En los datos, el archipiélago de San Andrés va en un recuadro cerca de la costa; aquí vuelve a su sitio.
  const ISLAS = 'San Andrés';
  const moverIslas = ([lon, lat]) => [lon - 4.2, lat + 1.9];

  // Trazo SVG (solo M, l y z) a anillos de coordenadas
  function anillos(d, islas) {
    const out = [];
    let cur = null, x = 0, y = 0, cmd = '';
    const t = d.match(/[Mlz]|-?\d*\.?\d+/g) || [];
    for (let i = 0; i < t.length;) {
      const k = t[i];
      if (k === 'M' || k === 'l' || k === 'z') {
        cmd = k; i++;
        if (k === 'z' && cur) { cur.push(cur[0]); out.push(cur); cur = null; }
        continue;
      }
      const a = +t[i], b = +t[i + 1]; i += 2;
      if (cmd === 'M') { x = a; y = b; cur = []; cmd = 'l'; } else { x += a; y += b; }
      let p = aLonLat(x, y);
      if (islas) p = moverIslas(p);
      cur.push(p);
    }
    return out;
  }
  const dentro = ([px, py], anillo) => {
    let c = false;
    for (let i = 0, j = anillo.length - 1; i < anillo.length; j = i++) {
      const [xi, yi] = anillo[i], [xj, yj] = anillo[j];
      if ((yi > py) !== (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi) c = !c;
    }
    return c;
  };
  // Agrupa anillos en polígonos: un anillo dentro de otro es su hueco (regla par-impar del SVG)
  function geometria(rs) {
    const polis = [];
    for (const r of rs) {
      const p = polis.find((q) => dentro(r[0], q[0]));
      if (p) p.push(r); else polis.push([r]);
    }
    return polis.length === 1 ? { type: 'Polygon', coordinates: polis[0] } : { type: 'MultiPolygon', coordinates: polis };
  }
  const caja = (rs) => {
    let w = 180, s = 90, e = -180, nn = -90;
    for (const r of rs) for (const [x, y] of r) { if (x < w) w = x; if (x > e) e = x; if (y < s) s = y; if (y > nn) nn = y; }
    return [[w, s], [e, nn]];
  };

  // Colores del mapa: salen de las variables CSS (claro u oscuro) leídas con un elemento de muestra
  const muestra = document.createElement('span');
  muestra.hidden = true;
  fig.appendChild(muestra);
  const color = (v) => { muestra.style.color = `var(${v})`; return getComputedStyle(muestra).color; };
  const COLORES = ['--gl-fondo', '--gl-agua', '--gl-via', '--gl-via-menor', '--gl-borde-via', '--gl-edificio', '--gl-texto', '--gl-halo',
    '--gl-sombra', '--gl-luz', '--gl-acento-relieve', '--gl-depto', '--gl-muni', '--acero', '--gl-pais'];
  const paleta = () => Object.fromEntries(COLORES.map((v) => [v, color(v)]));

  const nombre = ['coalesce', ['get', 'name:es'], ['get', 'name:latin'], ['get', 'name']];
  const FUENTE = ['Noto Sans Regular'];
  const ancho = (pares) => ['interpolate', ['exponential', 1.6], ['zoom'], ...pares];
  const EOX = 'https://tiles.maps.eox.at/?FORMAT=image/jpeg&VERSION=1.1.1&SERVICE=WMS&REQUEST=GetMap&LAYERS=s2cloudless-2022_3857&STYLES=&SRS=EPSG:3857&WIDTH=256&HEIGHT=256&BBOX={bbox-epsg-3857}';

  function estilo(c) {
    return {
      version: 8,
      glyphs: 'https://tiles.openfreemap.org/fonts/{fontstack}/{range}.pbf',
      sources: {
        osm: { type: 'vector', url: 'https://tiles.openfreemap.org/planet' },
        dem: { type: 'raster-dem', tiles: ['https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png'], encoding: 'terrarium', tileSize: 256, maxzoom: 13,
          attribution: '<a href="https://registry.opendata.aws/terrain-tiles/" target="_blank" rel="noopener noreferrer">Terrain Tiles</a>' },
        satelite: { type: 'raster', tiles: [EOX], tileSize: 256, maxzoom: 15,
          attribution: '<a href="https://cloudless.eox.at" target="_blank" rel="noopener noreferrer">EOxCloudless</a> por EOX IT Services GmbH (contiene datos modificados de Copernicus Sentinel 2022)' },
        munis: { type: 'geojson', data: { type: 'FeatureCollection', features: [] } },
        deptos: { type: 'geojson', data: { type: 'FeatureCollection', features: [] } },
      },
      layers: [
        { id: 'fondo', type: 'background', paint: { 'background-color': c['--gl-fondo'] } },
        { id: 'agua', type: 'fill', source: 'osm', 'source-layer': 'water', paint: { 'fill-color': c['--gl-agua'] } },
        { id: 'satelite', type: 'raster', source: 'satelite', layout: { visibility: 'none' }, paint: { 'raster-saturation': -0.25, 'raster-contrast': 0.05 } },
        { id: 'relieve', type: 'hillshade', source: 'dem', paint: {
          'hillshade-shadow-color': c['--gl-sombra'], 'hillshade-highlight-color': c['--gl-luz'],
          'hillshade-accent-color': c['--gl-acento-relieve'], 'hillshade-exaggeration': 0.55, 'hillshade-illumination-direction': 315,
        } },
        { id: 'rios', type: 'line', source: 'osm', 'source-layer': 'waterway', minzoom: 8, paint: { 'line-color': c['--gl-agua'], 'line-width': ancho([8, 0.6, 14, 2.4]) } },
        { id: 'edificios', type: 'fill', source: 'osm', 'source-layer': 'building', minzoom: 14, paint: { 'fill-color': c['--gl-edificio'], 'fill-opacity': ['interpolate', ['linear'], ['zoom'], 14, 0, 15, 1] } },
        { id: 'vias-menores', type: 'line', source: 'osm', 'source-layer': 'transportation', minzoom: 12,
          filter: ['match', ['get', 'class'], ['minor', 'service', 'track'], true, false],
          layout: { 'line-cap': 'round', 'line-join': 'round' },
          paint: { 'line-color': c['--gl-via-menor'], 'line-width': ancho([12, 0.6, 16, 7]) } },
        { id: 'vias-borde', type: 'line', source: 'osm', 'source-layer': 'transportation', minzoom: 9,
          filter: ['match', ['get', 'class'], ['motorway', 'trunk', 'primary', 'secondary', 'tertiary'], true, false],
          layout: { 'line-cap': 'round', 'line-join': 'round' },
          paint: { 'line-color': c['--gl-borde-via'], 'line-width': ancho([9, 1.4, 16, 16]) } },
        { id: 'vias', type: 'line', source: 'osm', 'source-layer': 'transportation', minzoom: 5,
          filter: ['match', ['get', 'class'], ['motorway', 'trunk', 'primary', 'secondary', 'tertiary'], true, false],
          layout: { 'line-cap': 'round', 'line-join': 'round' },
          paint: { 'line-color': c['--gl-via'], 'line-width': ancho([5, 0.4, 9, 0.9, 16, 13]) } },
        { id: 'pais', type: 'line', source: 'osm', 'source-layer': 'boundary', filter: ['==', ['get', 'admin_level'], 2],
          paint: { 'line-color': c['--gl-pais'], 'line-width': 1.2, 'line-dasharray': [3, 2] } },
        { id: 'munis-relleno', type: 'fill', source: 'munis', paint: {
          'fill-color': c['--acero'],
          'fill-opacity': ['interpolate', ['linear'], ['zoom'],
            11, ['case', ['boolean', ['feature-state', 'foco'], false], 0.42, ['boolean', ['feature-state', 'hover'], false], 0.3, 0],
            13, ['case', ['boolean', ['feature-state', 'foco'], false], 0.15, ['boolean', ['feature-state', 'hover'], false], 0.1, 0]],
        } },
        { id: 'munis-linea', type: 'line', source: 'munis', paint: {
          'line-color': c['--gl-muni'], 'line-width': ['interpolate', ['linear'], ['zoom'], 5, 0.3, 9, 0.8],
          'line-opacity': ['interpolate', ['linear'], ['zoom'], 9, 1, 11, 0],
        } },
        { id: 'munis-foco', type: 'line', source: 'munis', filter: ['==', ['id'], -1], paint: {
          'line-color': c['--acero'], 'line-width': 2.2, 'line-opacity': ['interpolate', ['linear'], ['zoom'], 11, 1, 13, 0.5],
        } },
        { id: 'deptos-linea', type: 'line', source: 'deptos', paint: {
          'line-color': c['--gl-depto'], 'line-width': ['interpolate', ['linear'], ['zoom'], 5, 0.9, 9, 1.6],
          'line-opacity': ['interpolate', ['linear'], ['zoom'], 10, 1, 12, 0.35],
        } },
        { id: 'nombres-vias', type: 'symbol', source: 'osm', 'source-layer': 'transportation_name', minzoom: 14,
          layout: { 'symbol-placement': 'line', 'text-field': nombre, 'text-font': FUENTE, 'text-size': 11.5 },
          paint: { 'text-color': c['--gl-texto'], 'text-halo-color': c['--gl-halo'], 'text-halo-width': 1.4 } },
        { id: 'lugares', type: 'symbol', source: 'osm', 'source-layer': 'place',
          filter: ['match', ['get', 'class'], ['city', 'town', 'village', 'suburb', 'neighbourhood'], true, false],
          layout: {
            'text-field': nombre, 'text-font': FUENTE, 'text-max-width': 8,
            'text-size': ['interpolate', ['linear'], ['zoom'],
              5, ['match', ['get', 'class'], 'city', 11, 'town', 10.5, 10],
              12, ['match', ['get', 'class'], 'city', 17, 'town', 13, 12]],
            'symbol-sort-key': ['match', ['get', 'class'], 'city', 0, 'town', 1, 2],
          },
          paint: { 'text-color': c['--gl-texto'], 'text-halo-color': c['--gl-halo'], 'text-halo-width': 1.5 } },
      ],
    };
  }
  // Qué propiedad de cada capa sigue a qué color, para cambiar de tema sin recargar el mapa
  const PINTURA = [
    ['fondo', 'background-color', '--gl-fondo'], ['agua', 'fill-color', '--gl-agua'], ['rios', 'line-color', '--gl-agua'],
    ['relieve', 'hillshade-shadow-color', '--gl-sombra'], ['relieve', 'hillshade-highlight-color', '--gl-luz'],
    ['relieve', 'hillshade-accent-color', '--gl-acento-relieve'], ['edificios', 'fill-color', '--gl-edificio'],
    ['vias-menores', 'line-color', '--gl-via-menor'], ['vias-borde', 'line-color', '--gl-borde-via'], ['vias', 'line-color', '--gl-via'],
    ['pais', 'line-color', '--gl-pais'], ['munis-relleno', 'fill-color', '--acero'], ['munis-linea', 'line-color', '--gl-muni'],
    ['munis-foco', 'line-color', '--acero'], ['deptos-linea', 'line-color', '--gl-depto'],
    ['nombres-vias', 'text-color', '--gl-texto'], ['nombres-vias', 'text-halo-color', '--gl-halo'],
    ['lugares', 'text-color', '--gl-texto'], ['lugares', 'text-halo-color', '--gl-halo'],
  ];
  // Capas del mapa base que se ocultan con la imagen satelital (los límites y los nombres quedan)
  const BASE = ['agua', 'rios', 'edificios', 'vias-menores', 'vias-borde', 'vias'];

  const webgl = (() => { try { const cv = document.createElement('canvas'); return !!(cv.getContext('webgl2') || cv.getContext('webgl')); } catch { return false; } })();
  if (!webgl) return;

  Promise.all([
    import('/mapa/maplibre-gl.mjs'),
    fetch('/municipios.json?v=3', { credentials: 'omit' }).then((r) => { if (!r.ok) throw new Error(r.status); return r.json(); }),
  ]).then(([gl, datos]) => iniciar(gl, datos)).catch(() => {
    estado.textContent = 'No se pudo cargar el mapa interactivo; se muestran los departamentos.';
  });

  function iniciar(gl, { deps, m }) {
    if (deps.length !== deptPaths.length) return;
    const esIslas = (di) => deps[di].startsWith(ISLAS);

    const cajasDepto = [];
    const deptos = deptPaths.map((p, i) => {
      const rs = anillos(p.getAttribute('d'), esIslas(i));
      cajasDepto.push(caja(rs));
      return { type: 'Feature', id: i, properties: { nombre: deps[i] }, geometry: geometria(rs) };
    });
    const cajasMuni = [];
    const munis = m.map(([nm, di, d], i) => {
      const rs = anillos(d, esIslas(di));
      cajasMuni.push(caja(rs));
      return { type: 'Feature', id: i, properties: { nombre: nm, depto: deps[di], di }, geometry: geometria(rs) };
    });
    const PAIS = [[-79.1, -4.3], [-66.8, 12.6]];

    // El SVG estático queda debajo hasta que el mapa carga; si MapLibre falla, vuelve a quedar solo
    lienzo.classList.add('con-gl');
    let c = paleta();
    const mapa = new gl.Map({
      container: lienzo,
      style: estilo(c),
      bounds: PAIS,
      fitBoundsOptions: { padding: 24 },
      minZoom: 3.5,
      maxZoom: 18,
      maxBounds: [[-92, -12], [-58, 20]],
      dragRotate: false,
      pitchWithRotate: false,
      cooperativeGestures: true,
      attributionControl: { compact: true, customAttribution: '<a href="https://openfreemap.org" target="_blank" rel="noopener noreferrer">OpenFreeMap</a> · <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noopener noreferrer">© OpenStreetMap</a>' },
      locale: {
        'CooperativeGesturesHandler.WindowsHelpText': 'Usa Ctrl + rueda del ratón para acercar el mapa',
        'CooperativeGesturesHandler.MacHelpText': 'Usa ⌘ + rueda del ratón para acercar el mapa',
        'CooperativeGesturesHandler.MobileHelpText': 'Usa dos dedos para mover el mapa',
        'NavigationControl.ZoomIn': 'Acercar',
        'NavigationControl.ZoomOut': 'Alejar',
        'NavigationControl.ResetBearing': 'Orientar al norte',
      },
    });
    mapa.addControl(new gl.NavigationControl({ showCompass: false }), 'top-right');
    mapa.touchZoomRotate.disableRotation();

    // Filtros: departamento (lista), municipio (búsqueda con sugerencias) y capa (mapa o satélite)
    const NS = 'http://www.w3.org/2000/svg';
    const mk = (tag, attrs, text) => {
      const el = document.createElement(tag);
      for (const k in attrs) el.setAttribute(k, attrs[k]);
      if (text) el.textContent = text;
      return el;
    };
    const ico = (cls, d) => {
      const s = document.createElementNS(NS, 'svg');
      s.setAttribute('viewBox', '0 0 24 24');
      s.setAttribute('aria-hidden', 'true');
      if (cls) s.setAttribute('class', cls);
      const p = document.createElementNS(NS, 'path');
      p.setAttribute('d', d);
      s.appendChild(p);
      return s;
    };
    const filtro = (etiqueta, control, icono, flecha) => {
      const w = mk('label', { class: 'filtro' });
      w.appendChild(mk('span', { class: 'filtro-etq' }, etiqueta));
      const campo = mk('span', { class: 'filtro-campo' });
      campo.append(icono, control);
      if (flecha) campo.appendChild(ico('flecha', 'm6 9 6 6 6-6'));
      w.appendChild(campo);
      return w;
    };
    const selDepto = mk('select', { id: 'mapa-depto' });
    selDepto.appendChild(mk('option', { value: '' }, 'Todo el país'));
    deps.forEach((d, i) => selDepto.appendChild(mk('option', { value: String(i) }, d)));
    const buscar = mk('input', { id: 'mapa-buscar', type: 'search', list: 'mapa-lista', autocomplete: 'off', spellcheck: 'false', placeholder: 'Escribe un municipio' });
    const lista = mk('datalist', { id: 'mapa-lista' });
    const porTexto = new Map();
    m.forEach(([nm, di], i) => {
      const txt = `${nm} (${deps[di]})`;
      porTexto.set(txt.toLowerCase(), i);
      lista.appendChild(mk('option', { value: txt }));
    });
    const volver = mk('button', { type: 'button', class: 'volver' });
    volver.append(ico('', 'M4 12a8 8 0 1 0 2.4-5.7M4 4.5v3.8h3.8'), document.createTextNode('Todo el país'));
    volver.hidden = true;
    // Capa: dos botones que se excluyen; aria-pressed dice cuál está activo
    const capas = mk('div', { class: 'capas', role: 'group', 'aria-label': 'Capa del mapa' });
    const bMapa = mk('button', { type: 'button', 'aria-pressed': 'true' }, 'Mapa');
    const bSat = mk('button', { type: 'button', 'aria-pressed': 'false' }, 'Satélite');
    capas.append(bMapa, bSat);
    controles.append(
      filtro('Departamento', selDepto, ico('ico', 'M3.5 6.5 9 4l6 2.5 5.5-2.5v13L15 19.5 9 17l-5.5 2.5v-13ZM9 4v13M15 6.5v13'), true),
      filtro('Municipio', buscar, ico('ico', 'M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13ZM20 20l-4.6-4.6'), false),
      lista,
      volver,
    );
    controles.hidden = false;
    lienzo.appendChild(capas);

    const tip = mk('div', { class: 'mapa-tip', 'aria-hidden': 'true', hidden: '' });
    const tipNombre = mk('strong');
    const tipDepto = mk('span');
    tip.append(tipNombre, tipDepto);
    lienzo.appendChild(tip);

    let listo = false, hover = null, foco = null, satelite = false;
    const mover = (b, maxZoom) => mapa.fitBounds(b, { padding: 36, maxZoom, duration: quieto.matches ? 0 : 1400 });
    const marcar = (id) => {
      if (foco !== null) mapa.setFeatureState({ source: 'munis', id: foco }, { foco: false });
      foco = id;
      if (id !== null) mapa.setFeatureState({ source: 'munis', id }, { foco: true });
      mapa.setFilter('munis-foco', ['==', ['id'], id === null ? -1 : id]);
    };

    function verMuni(i) {
      if (!listo) return;
      marcar(i);
      mover(cajasMuni[i], 13.5);
      const [nm, di] = m[i];
      selDepto.value = String(di);
      estado.textContent = `${nm}, ${deps[di]}.`;
      volver.hidden = false;
    }
    function verDepto(di) {
      if (!listo) return;
      marcar(null);
      buscar.value = '';
      if (di < 0) {
        mover(PAIS, 6);
        estado.textContent = '';
        volver.hidden = true;
        selDepto.value = '';
        return;
      }
      mover(cajasDepto[di], 10);
      const cuenta = m.filter((x) => x[1] === di).length;
      estado.textContent = `${deps[di]}: ${n.format(cuenta)} ${cuenta === 1 ? 'unidad municipal' : 'unidades municipales'}.`;
      volver.hidden = false;
    }
    function verCapa(sat) {
      satelite = sat;
      bMapa.setAttribute('aria-pressed', String(!sat));
      bSat.setAttribute('aria-pressed', String(sat));
      lienzo.classList.toggle('en-satelite', sat);
      mapa.setLayoutProperty('satelite', 'visibility', sat ? 'visible' : 'none');
      for (const capa of BASE) mapa.setLayoutProperty(capa, 'visibility', sat ? 'none' : 'visible');
      mapa.setPaintProperty('relieve', 'hillshade-exaggeration', sat ? 0.25 : 0.55);
      pintarTextos();
    }
    // Sobre la imagen satelital los nombres y límites van claros, con halo oscuro
    function pintarTextos() {
      const texto = satelite ? '#f4f5f2' : c['--gl-texto'];
      const halo = satelite ? 'rgba(12,14,13,.85)' : c['--gl-halo'];
      for (const capa of ['lugares', 'nombres-vias']) {
        mapa.setPaintProperty(capa, 'text-color', texto);
        mapa.setPaintProperty(capa, 'text-halo-color', halo);
      }
      mapa.setPaintProperty('deptos-linea', 'line-color', satelite ? 'rgba(244,245,242,.9)' : c['--gl-depto']);
      mapa.setPaintProperty('munis-linea', 'line-color', satelite ? 'rgba(244,245,242,.45)' : c['--gl-muni']);
    }

    selDepto.addEventListener('change', () => verDepto(selDepto.value === '' ? -1 : +selDepto.value));
    buscar.addEventListener('input', () => {
      const i = porTexto.get(buscar.value.trim().toLowerCase());
      if (i !== undefined) verMuni(i);
    });
    volver.addEventListener('click', () => verDepto(-1));
    bMapa.addEventListener('click', () => { if (listo && satelite) verCapa(false); });
    bSat.addEventListener('click', () => { if (listo && !satelite) verCapa(true); });

    let cargado = false;
    const fallar = () => {
      if (cargado) return;
      mapa.remove();
      lienzo.classList.remove('con-gl');
      controles.hidden = true;
      capas.remove();
      estado.textContent = 'No se pudo cargar el mapa interactivo; se muestran los departamentos.';
    };
    mapa.on('error', (e) => { if (!cargado && e && e.error && /style/i.test(String(e.error.message))) fallar(); });
    const espera = setTimeout(fallar, 20000);
    mapa.on('load', () => {
      cargado = true;
      clearTimeout(espera);
      svg.remove();
      mapa.getSource('deptos').setData({ type: 'FeatureCollection', features: deptos });
      mapa.getSource('munis').setData({ type: 'FeatureCollection', features: munis });
      listo = true;
    });
    mapa.on('mousemove', 'munis-relleno', (e) => {
      const f = e.features && e.features[0];
      if (!f) return;
      if (hover !== f.id) {
        if (hover !== null) mapa.setFeatureState({ source: 'munis', id: hover }, { hover: false });
        hover = f.id;
        mapa.setFeatureState({ source: 'munis', id: hover }, { hover: true });
        tipNombre.textContent = f.properties.nombre;
        tipDepto.textContent = f.properties.depto;
      }
      mapa.getCanvas().style.cursor = 'pointer';
      tip.hidden = false;
      const w = tip.offsetWidth, h = tip.offsetHeight, r = lienzo.getBoundingClientRect();
      const x = e.point.x, y = e.point.y;
      const izq = x + 16 + w > r.width ? x - 16 - w : x + 16;
      const arr = y - 14 - h < 0 ? y + 18 : y - 14 - h;
      tip.style.translate = `${Math.max(0, izq)}px ${arr}px`;
    });
    mapa.on('mouseleave', 'munis-relleno', () => {
      if (hover !== null) mapa.setFeatureState({ source: 'munis', id: hover }, { hover: false });
      hover = null;
      tip.hidden = true;
      mapa.getCanvas().style.cursor = '';
    });
    mapa.on('click', 'munis-relleno', (e) => {
      const f = e.features && e.features[0];
      if (f) verMuni(f.id);
    });
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && !volver.hidden) verDepto(-1); });

    // Cambio de tema: se repintan las capas con los colores nuevos, sin recargar teselas
    document.addEventListener('tema', () => requestAnimationFrame(() => {
      c = paleta();
      for (const [capa, prop, v] of PINTURA) if (mapa.getLayer(capa)) mapa.setPaintProperty(capa, prop, c[v]);
      if (satelite) pintarTextos();
    }));
  }
})();
