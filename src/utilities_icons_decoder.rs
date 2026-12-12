//! AVIF adapter called only by the private icon worker, before GUI startup.
use polymath_icon_tools::{
    Error, MAX_INPUT_BYTES, MAX_INPUT_EDGE, MAX_INPUT_PIXELS, Raster, Result,
};

fn error(class: &str, message: &str) -> Error {
    Error {
        class: class.into(),
        message: message.into(),
    }
}

fn dimensions(width: u32, height: u32) -> Result<()> {
    if width == 0
        || height == 0
        || width > MAX_INPUT_EDGE
        || height > MAX_INPUT_EDGE
        || u64::from(width) * u64::from(height) > MAX_INPUT_PIXELS
    {
        return Err(error(
            "pixel-limit",
            "Choose an icon source within 16 million pixels and a 16,384-pixel edge.",
        ));
    }
    Ok(())
}

pub(crate) fn decode_avif(bytes: &[u8]) -> Result<Raster> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(error("input-limit", "Icon source exceeds 32 MiB."));
    }
    if lightcraft_codecs::sniff(bytes) != Some(lightcraft_codecs::Format::Avif) {
        return Err(error(
            "image-format",
            "The icon AVIF adapter requires AVIF image data.",
        ));
    }
    let header = lightcraft_codecs::read_header(bytes)
        .map_err(|_| error("invalid-image", "Could not read the AVIF image header."))?;
    dimensions(header.width, header.height)?;
    let decoded = lightcraft_codecs::decode_avif_bounded(
        bytes,
        lightcraft_codecs::DecodeOptions {
            max_size: None,
            max_pixels: MAX_INPUT_PIXELS,
        },
        256 * 1024 * 1024,
    )
    .map_err(|_| {
        error(
            "invalid-image",
            "Could not decode AVIF within the icon image limits.",
        )
    })?;
    // The codec applies the AVIF container orientation; do not apply EXIF again.
    dimensions(decoded.width, decoded.height)?;
    let rgba = decoded.to_srgb8();
    drop(decoded);
    let width = u32::try_from(rgba.width)
        .map_err(|_| error("pixel-limit", "AVIF width exceeds the icon limit."))?;
    let height = u32::try_from(rgba.height)
        .map_err(|_| error("pixel-limit", "AVIF height exceeds the icon limit."))?;
    Raster::new(width, height, rgba.data.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine, engine::general_purpose::STANDARD};

    #[test]
    fn independent_avif_orientation_alpha_and_truncation_goldens() {
        let fixtures: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/icon-tools/avif.json")).unwrap();
        let cases = fixtures["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 10);
        for case in cases {
            let name = case["name"].as_str().unwrap();
            let bytes = STANDARD
                .decode(case["inputBase64"].as_str().unwrap())
                .unwrap();
            let expected = &case["expected"];
            let result = decode_avif(&bytes);
            if expected["ok"] == false {
                let failure = result
                    .err()
                    .unwrap_or_else(|| panic!("{name}: accepted malformed AVIF"));
                assert!(
                    expected["allowedErrorClasses"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|class| class.as_str() == Some(failure.class.as_str())),
                    "{name}: {}",
                    failure.class
                );
                continue;
            }
            let raster = result.unwrap_or_else(|error| panic!("{name}: {}", error.message));
            assert_eq!(
                u64::from(raster.width),
                expected["width"].as_u64().unwrap(),
                "{name}"
            );
            assert_eq!(
                u64::from(raster.height),
                expected["height"].as_u64().unwrap(),
                "{name}"
            );
            let pixels = expected["rgba"].as_array().unwrap();
            assert_eq!(raster.rgba.len(), pixels.len(), "{name}");
            for (index, (actual, expected_pixel)) in raster.rgba.iter().zip(pixels).enumerate() {
                let limit = if index % 4 == 3 {
                    "alphaTolerance"
                } else {
                    "rgbTolerance"
                };
                let difference = u64::from(*actual).abs_diff(expected_pixel.as_u64().unwrap());
                assert!(
                    difference <= expected[limit].as_u64().unwrap(),
                    "{name}: channel {index} differs by {difference}"
                );
            }
        }
    }

    #[test]
    fn avif_adapter_rejects_other_formats_and_checks_dimensions_before_pixels() {
        assert!(decode_avif(b"not an AVIF").is_err());
        assert!(dimensions(0, 1).is_err());
        assert!(dimensions(16385, 1).is_err());
        assert!(dimensions(4001, 4000).is_err());
        assert!(dimensions(4000, 4000).is_ok());
    }
    #[test]
    fn avif_adapter_decodes_the_independent_image_fixture() {
        let bytes = include_bytes!("../tests/fixtures/qr-scanner-independent/ascii-avif.avif");
        let raster = decode_avif(bytes).unwrap();
        assert_eq!((raster.width, raster.height), (132, 132));
        assert_eq!(raster.rgba.len(), 132 * 132 * 4);
        assert!(raster.rgba.chunks_exact(4).all(|pixel| pixel[3] == 255));
        assert!(raster.rgba.chunks_exact(4).any(|pixel| pixel[0] < 32));
        assert!(raster.rgba.chunks_exact(4).any(|pixel| pixel[0] > 223));
    }
}
