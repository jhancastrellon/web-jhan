# web-jhan

Sitio personal de Jhan Castrellón. Rust compilado a WebAssembly y servido desde un Cloudflare Worker.

- Contenido editable: `src/content.rs`
- Plantilla HTML: `src/page.rs` · Estilos: `assets/styles.css`
- Rutas y cabeceras de seguridad: `src/lib.rs`

## Desarrollo

```sh
cargo test
npx wrangler dev
```

## Despliegue

En Cloudflare: Workers & Pages → Create → Import a repository → este repo.
El comando de build está en `wrangler.toml`.
