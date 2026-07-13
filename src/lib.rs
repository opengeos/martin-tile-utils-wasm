//! WebAssembly bindings for [`martin_tile_utils`].
//!
//! Martin's tile-format detection and web-mercator tile math are pure,
//! dependency-light Rust, so they compile to `wasm32-unknown-unknown` unchanged
//! and run in the browser. This crate wraps that logic in a small, JS-friendly
//! API exposed through [`wasm-bindgen`](https://docs.rs/wasm-bindgen).
//!
//! The server side of Martin (actix/tokio, Postgres, SQLite/DuckDB, filesystem
//! I/O) does **not** target wasm — only this portable tile-format and coordinate
//! layer does.
//!
//! # Building
//!
//! ```sh
//! wasm-pack build --target web       # -> pkg/ (browser/Node ES module)
//! cargo test                         # native unit tests
//! node tests/node-test.mjs           # Node integration test against pkg/
//! ```
//!
//! On every non-wasm target this crate is plain Rust: the [`wasm-bindgen`]
//! dependency and the generated bindings are compiled in only under
//! `cfg(target_arch = "wasm32")`, keeping the native workspace build untouched.

use martin_tile_utils::{Encoding, Format, TileInfo};

/// Stable lower-case name for a tile [`Format`] (e.g. `"png"`, `"mvt"`).
#[must_use]
pub fn format_name(format: Format) -> &'static str {
    match format {
        Format::Gif => "gif",
        Format::Jpeg => "jpeg",
        Format::Json => "json",
        Format::Mvt => "mvt",
        Format::Mlt => "mlt",
        Format::Png => "png",
        Format::Webp => "webp",
        Format::Avif => "avif",
    }
}

/// Stable lower-case name for a tile [`Encoding`] (e.g. `"gzip"`, `"internal"`).
#[must_use]
pub fn encoding_name(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Uncompressed => "uncompressed",
        Encoding::Internal => "internal",
        Encoding::Gzip => "gzip",
        Encoding::Zlib => "zlib",
        Encoding::Brotli => "brotli",
        Encoding::Zstd => "zstd",
    }
}

/// The result of sniffing raw tile bytes: format, compression, and MIME type,
/// all as owned strings so it crosses the wasm boundary cleanly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    /// Detected format name, see [`format_name`].
    pub format: String,
    /// Detected compression name, see [`encoding_name`].
    pub encoding: String,
    /// HTTP `Content-Type` for the detected format.
    pub content_type: String,
}

/// Sniff the format and compression of raw tile bytes, transparently unwrapping
/// gzip/zlib to inspect the inner payload — exactly as Martin does when serving.
#[must_use]
pub fn detect(data: &[u8]) -> Detected {
    let info = TileInfo::detect(data);
    Detected {
        format: format_name(info.format).to_string(),
        encoding: encoding_name(info.encoding).to_string(),
        content_type: info.format.content_type().to_string(),
    }
}

/// The `[x, y]` slippy-map tile covering `(lng, lat)` degrees at `zoom`.
#[must_use]
pub fn tile_index(lng: f64, lat: f64, zoom: u8) -> [u32; 2] {
    let (x, y) = martin_tile_utils::tile_index(lng, lat, zoom);
    [x, y]
}

/// `WebMercator` meters (EPSG:3857) to `[lon, lat]` degrees (EPSG:4326).
#[must_use]
pub fn webmercator_to_wgs84(x: f64, y: f64) -> [f64; 2] {
    let (lon, lat) = martin_tile_utils::webmercator_to_wgs84(x, y);
    [lon, lat]
}

/// `[lon, lat]` degrees (EPSG:4326) to `WebMercator` meters `[x, y]` (EPSG:3857).
#[must_use]
pub fn wgs84_to_webmercator(lon: f64, lat: f64) -> [f64; 2] {
    let (x, y) = martin_tile_utils::wgs84_to_webmercator(lon, lat);
    [x, y]
}

/// A geographic bbox `[west, south, east, north]` to the covered tile range
/// `[min_x, min_y, max_x, max_y]` at `zoom`.
#[must_use]
pub fn bbox_to_xyz(west: f64, south: f64, east: f64, north: f64, zoom: u8) -> [u32; 4] {
    let (min_x, min_y, max_x, max_y) =
        martin_tile_utils::bbox_to_xyz(west, south, east, north, zoom);
    [min_x, min_y, max_x, max_y]
}

/// The `wasm-bindgen` surface. Compiled only when targeting wasm; on native
/// targets the pure functions above are the whole crate.
#[cfg(target_arch = "wasm32")]
mod bindings {
    use wasm_bindgen::prelude::wasm_bindgen;

    /// Detected tile format + encoding, surfaced to JS as
    /// `{ format, encoding, contentType }`.
    #[wasm_bindgen(getter_with_clone)]
    pub struct TileInfo {
        pub format: String,
        pub encoding: String,
        #[wasm_bindgen(js_name = contentType)]
        pub content_type: String,
    }

    /// Sniff the format and compression of raw tile bytes.
    #[wasm_bindgen(js_name = detectTileInfo)]
    #[must_use]
    pub fn detect_tile_info(data: &[u8]) -> TileInfo {
        let d = super::detect(data);
        TileInfo {
            format: d.format,
            encoding: d.encoding,
            content_type: d.content_type,
        }
    }

    /// Just the format name (e.g. `"png"`, `"mvt"`) of raw tile bytes.
    #[wasm_bindgen(js_name = detectFormat)]
    #[must_use]
    pub fn detect_format(data: &[u8]) -> String {
        super::detect(data).format
    }

    /// The `[x, y]` tile covering `(lng, lat)` at `zoom`.
    #[wasm_bindgen(js_name = tileIndex)]
    #[must_use]
    pub fn tile_index(lng: f64, lat: f64, zoom: u8) -> Vec<u32> {
        super::tile_index(lng, lat, zoom).to_vec()
    }

    /// `WebMercator` meters to `[lon, lat]` degrees.
    #[wasm_bindgen(js_name = webmercatorToWgs84)]
    #[must_use]
    pub fn webmercator_to_wgs84(x: f64, y: f64) -> Vec<f64> {
        super::webmercator_to_wgs84(x, y).to_vec()
    }

    /// `[lon, lat]` degrees to `WebMercator` meters `[x, y]`.
    #[wasm_bindgen(js_name = wgs84ToWebmercator)]
    #[must_use]
    pub fn wgs84_to_webmercator(lon: f64, lat: f64) -> Vec<f64> {
        super::wgs84_to_webmercator(lon, lat).to_vec()
    }

    /// A geographic bbox `[w, s, e, n]` to tile range `[min_x, min_y, max_x, max_y]`.
    #[wasm_bindgen(js_name = bboxToXyz)]
    #[must_use]
    pub fn bbox_to_xyz(west: f64, south: f64, east: f64, north: f64, zoom: u8) -> Vec<u32> {
        super::bbox_to_xyz(west, south, east, north, zoom).to_vec()
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;
    use rstest::rstest;

    use super::{bbox_to_xyz, detect, tile_index, webmercator_to_wgs84, wgs84_to_webmercator};

    #[rstest]
    #[case(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a], "png", "internal", "image/png")]
    #[case(&[0x47, 0x49, 0x46, 0x38, 0x39, 0x61], "gif", "internal", "image/gif")]
    #[case(&[0xff, 0xd8, 0xff, 0xe0], "jpeg", "internal", "image/jpeg")]
    fn detects_raster(
        #[case] bytes: &[u8],
        #[case] format: &str,
        #[case] encoding: &str,
        #[case] content_type: &str,
    ) {
        let d = detect(bytes);
        assert_eq!(d.format, format);
        assert_eq!(d.encoding, encoding);
        assert_eq!(d.content_type, content_type);
    }

    #[test]
    fn detects_gzipped_json_as_json() {
        use std::io::Write as _;

        // gzip-wrap real GeoJSON — Martin unwraps it and sniffs the inner JSON.
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder
            .write_all(br#"{"type":"FeatureCollection","features":[]}"#)
            .expect("gzip write");
        let gzip = encoder.finish().expect("gzip finish");

        let d = detect(&gzip);
        assert_eq!(d.format, "json");
        assert_eq!(d.encoding, "gzip");
    }

    #[test]
    fn locates_london_tile() {
        assert_eq!(tile_index(-0.1276, 51.5072, 12), [2046, 1362]);
    }

    #[test]
    fn bbox_covers_world_at_z0() {
        assert_eq!(bbox_to_xyz(-180.0, -85.0, 180.0, 85.0, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn projection_round_trips() {
        let [x, y] = wgs84_to_webmercator(-0.1276, 51.5072);
        let [lon, lat] = webmercator_to_wgs84(x, y);
        assert_relative_eq!(lon, -0.1276, epsilon = 1e-6);
        assert_relative_eq!(lat, 51.5072, epsilon = 1e-6);
    }
}
