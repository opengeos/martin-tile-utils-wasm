// Integration test: load the wasm-pack `--target web` bundle in Node and
// exercise the real compiled crate. Run via `just test-wasm` (which builds the
// `pkg/` bundle first). Exits non-zero on any failure.
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';

const pkgDir = fileURLToPath(new URL('../pkg/', import.meta.url));
const init = (await import(pkgDir + 'martin_tile_utils_wasm.js')).default;
const wasm = (await import(pkgDir + 'martin_tile_utils_wasm.js'));
await init({ module_or_path: readFileSync(pkgDir + 'martin_tile_utils_wasm_bg.wasm') });

let pass = 0;
let fail = 0;
const eq = (label, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want);
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${label}: ${JSON.stringify(got)}${ok ? '' : ` (want ${JSON.stringify(want)})`}`);
  ok ? pass++ : fail++;
};

// Raster formats: already-compressed, so encoding is "internal".
eq('detectFormat(PNG)', wasm.detectFormat(new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])), 'png');
eq('detectFormat(GIF)', wasm.detectFormat(new Uint8Array([0x47, 0x49, 0x46, 0x38, 0x39, 0x61])), 'gif');
eq('detectFormat(JPEG)', wasm.detectFormat(new Uint8Array([0xff, 0xd8, 0xff, 0xe0])), 'jpeg');

{
  const png = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const info = wasm.detectTileInfo(png);
  eq('detectTileInfo(PNG).encoding', info.encoding, 'internal');
  eq('detectTileInfo(PNG).contentType', info.contentType, 'image/png');
  info.free();
}

// Vector path: gzip-wrapped GeoJSON — exercises the real gzip decode inside wasm.
{
  const gz = new Uint8Array(gzipSync(Buffer.from('{"type":"FeatureCollection","features":[]}')));
  const info = wasm.detectTileInfo(gz);
  eq('gzip GeoJSON format', info.format, 'json');
  eq('gzip GeoJSON encoding', info.encoding, 'gzip');
  info.free();
}

// Tile math + projection.
eq('tileIndex(London, z12)', Array.from(wasm.tileIndex(-0.1276, 51.5072, 12)), [2046, 1362]);
eq('bboxToXyz(world, z0)', Array.from(wasm.bboxToXyz(-180, -85, 180, 85, 0)), [0, 0, 0, 0]);

{
  const [x, y] = wasm.wgs84ToWebmercator(-0.1276, 51.5072);
  const [lon, lat] = wasm.webmercatorToWgs84(x, y);
  const ok = Math.abs(lon + 0.1276) < 1e-6 && Math.abs(lat - 51.5072) < 1e-6;
  console.log(`${ok ? 'ok  ' : 'FAIL'} wgs84<->webmercator round-trip: lon=${lon.toFixed(6)} lat=${lat.toFixed(6)}`);
  ok ? pass++ : fail++;
}

console.log(`\n${pass} passed, ${fail} failed`);
process.exit(fail ? 1 : 0);
