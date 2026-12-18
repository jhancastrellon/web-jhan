# web-jhan

Sitio personal de Jhan Castrellón. Rust compilado a WebAssembly y servido desde un Cloudflare Worker.

- Contenido editable: `src/content.rs` (la presentación y la experiencia son un borrador: corrígelas antes de publicar)
- Plantilla HTML: `src/page.rs` · Estilos: `assets/styles.css`
- Rutas y cabeceras de seguridad: `src/lib.rs`
- Mapa interactivo: `assets/mapa.js`, el único JavaScript del sitio. La CSP permite solo un script del propio origen. Sin él la página muestra los 33 departamentos.

## Datos del mapa y del relieve

Los archivos generados se incluyen en el binario y no cambian en tiempo de ejecución.

| Archivo | Origen | Licencia |
|---|---|---|
| `assets/municipios.json`, `src/departamentos.rs` | [geoBoundaries](https://www.geoboundaries.org) gbOpen COL, ADM1 y ADM2 simplificados (fuente: DANE, marco geoestadístico 2020), proyectados a Web Mercator zoom 7 | CC BY 4.0 |
| `assets/relieve-portada.png`, `assets/relieve-colombia.png` | Sombreado de relieve (luz del noroeste, altura 38°, exageración vertical 2,6) calculado con teselas Terrarium zoom 7 de [Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) en AWS Open Data | Ver la ficha de Terrain Tiles |

`assets/relieve-mapa.png` es el mismo relieve en color hipsométrico (12 bandas de altitud, PNG de paleta) con el recorte y la proyección del mapa. Va como imagen debajo del SVG, y los municipios se dibujan encima con relleno transparente.

El botón de tema del pie es una casilla oculta más `:has()` en CSS: invierte el modo del sistema sin JavaScript y no recuerda la elección al recargar.

El relieve de la portada y de la silueta es una imagen en grises; el CSS la tiñe con el color de acento (`mix-blend-mode: color`) y la invierte en modo oscuro.
Si cambias los datos, el `viewBox` del SVG (`VIEW_W` y `VIEW_H`) y el JSON deben coincidir: lo comprueba `cargo test`.

## Desarrollo

```sh
cargo test
npx wrangler dev
```

## Despliegue

En Cloudflare: Workers & Pages → Create → Import a repository → este repo.
El comando de build está en `wrangler.toml`.
