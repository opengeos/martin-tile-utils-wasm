# martin-tile-utils-wasm

[![npm](https://img.shields.io/npm/v/@opengeos/martin-tile-utils-wasm.svg)](https://www.npmjs.com/package/@opengeos/martin-tile-utils-wasm)
[![CI](https://github.com/opengeos/martin-tile-utils-wasm/actions/workflows/ci.yml/badge.svg)](https://github.com/opengeos/martin-tile-utils-wasm/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)

WebAssembly bindings for [`martin-tile-utils`](https://crates.io/crates/martin-tile-utils) —
the tile-format/compression detection and web-mercator tile math from the
[Martin](https://github.com/maplibre/martin) tile server, compiled to
`wasm32-unknown-unknown` and callable from JavaScript.

Martin's server crates depend on the actix/tokio runtime, TCP Postgres, C
SQLite/DuckDB clients, and filesystem I/O, so they do **not** target wasm.
`martin-tile-utils`, by contrast, is pure, dependency-light Rust and ports to
the browser unchanged. This package exposes it.

> **Scope:** this is the portable **tile-coordinate + format-detection** layer.
> It does *not* encode geometry into MVT vector tiles — for that, use a tiler
> such as [`@maplibre/geojson-vt`](https://github.com/maplibre/geojson-vt) +
> [`@maplibre/vt-pbf`](https://github.com/maplibre/vt-pbf).

## Install

```sh
npm install @opengeos/martin-tile-utils-wasm
```

## Usage

The package is built with wasm-pack's `web` target: import it, call `init()`
once, then use the functions. Works in browsers, Node, Deno, and bundlers
(Vite/webpack/rollup).

```js
import init, {
  detectFormat, detectTileInfo, tileIndex,
  webmercatorToWgs84, wgs84ToWebmercator, bboxToXyz,
} from '@opengeos/martin-tile-utils-wasm';

await init();

detectFormat(bytes);             // "png" | "mvt" | "json" | ...   (Uint8Array in)
const i = detectTileInfo(bytes); // { format, encoding, contentType }; call i.free() when done
tileIndex(-0.1276, 51.5072, 12); // Uint32Array [x, y]
wgs84ToWebmercator(lon, lat);    // Float64Array [x, y]  (EPSG:3857 meters)
webmercatorToWgs84(x, y);        // Float64Array [lon, lat]  (EPSG:4326 degrees)
bboxToXyz(w, s, e, n, zoom);     // Uint32Array [minX, minY, maxX, maxY]
```

`detectTileInfo` transparently gunzips/inflates its input to sniff the inner
format, exactly as Martin does when serving tiles.

## Develop

Requires the wasm target and [`wasm-pack`](https://github.com/rustwasm/wasm-pack):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

cargo test                        # native unit tests (pure Rust core)
wasm-pack build --target web      # -> pkg/
node tests/node-test.mjs          # Node integration test against pkg/
```

On every non-wasm target this crate is plain Rust — `wasm-bindgen` and the
generated bindings are pulled in only under `cfg(target_arch = "wasm32")`.

## Releasing

Publishing is automated: bump `version` in `Cargo.toml`, then cut a
[GitHub Release](../../releases/new). The `npm-publish` workflow builds the
scoped package and runs `npm publish --access public` using the repository's
`NPM_TOKEN` secret.

## License

MIT © Qiusheng Wu and contributors. Wraps `martin-tile-utils`
(MIT OR Apache-2.0) © the MapLibre contributors.
