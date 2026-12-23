# web-jhan

Sitio personal de Jhan Castrellón. Rust compilado a WebAssembly y servido desde un Cloudflare Worker.

- Contenido editable: `src/content.rs` (presentación de «Acerca de» y redes)
- Plantilla HTML: `src/page.rs` · Estilos: `assets/styles.css`
- Logo y favicon: el cóndor de `src/condor.rs` (el favicon, `assets/favicon.svg`, usa los mismos trazos)
- Rutas y cabeceras de seguridad: `src/lib.rs`
- Mapa interactivo y cambio de tema: `assets/mapa.js`, el único JavaScript del sitio. La CSP permite solo un script del propio origen. Sin él la página muestra los 33 departamentos y el tema cambia sin animación.
- Tipografía: Google Sans Flex autoalojada en `assets/fuentes/` (subconjunto latino, ejes de peso y tamaño óptico), con su licencia SIL OFL 1.1 publicada en `/fuentes/OFL.txt`.

## Datos del mapa y del relieve

Los archivos generados se incluyen en el binario y no cambian en tiempo de ejecución.

| Archivo | Origen | Licencia |
|---|---|---|
| `assets/municipios.json`, `src/departamentos.rs` | [geoBoundaries](https://www.geoboundaries.org) gbOpen COL, ADM1 y ADM2 simplificados (fuente: DANE, marco geoestadístico 2020), proyectados a Web Mercator zoom 7 | CC BY 4.0 |
| `assets/relieve-portada.png` | Sombreado de relieve (luz del noroeste, altura 38°, exageración vertical 2,6) calculado con teselas Terrarium zoom 7 de [Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) en AWS Open Data | Ver la ficha de Terrain Tiles |

El mapa es monocromo: los municipios se rellenan en gris y el azul acero marca lo que se señala. `/colombia.svg` es la silueta del país, generada en Rust con los 33 departamentos; la transición del tema la usa como máscara.

El botón de tema del pie es una casilla oculta más `:has()` en CSS: invierte el modo del sistema sin JavaScript y no recuerda la elección al recargar.

El relieve de la portada y del pie es una imagen en grises; el CSS la oscurece a un carbón monocromo, igual en los dos temas.
Si cambias los datos, el `viewBox` del SVG (`VIEW_W` y `VIEW_H`) y el JSON deben coincidir: lo comprueba `cargo test`.

## Desarrollo

```sh
cargo test
npx wrangler dev
```

## Despliegue

En Cloudflare: Workers & Pages → Create → Import a repository → este repo.
El comando de build está en `wrangler.toml`.
