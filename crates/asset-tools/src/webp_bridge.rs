//! Optional host codec bridge, copied into the native adapter only when wired.
//! Uses the same cached pure-Rust encoder directly, moving the pixel allocation
//! into its Image instead of copying through the borrowed lightcraft wrapper.
//! The codec itself is synchronous and has no cancellation hook; call on the
//! single owned export worker, check before/after, discard stage on cancellation.
use crate::{Control, Error, Raster, WebpEncoder, checkpoint, export_error};
use std::io::Write;
pub struct NativeWebp;
impl WebpEncoder for NativeWebp {
    fn encode(
        &self,
        raster: Raster,
        quality: u8,
        output: &mut dyn Write,
        control: &dyn Control,
    ) -> Result<(), Error> {
        checkpoint(control)?;
        let expected = u64::from(raster.width) * u64::from(raster.height) * 4;
        if expected != raster.rgba.len() as u64 || expected > crate::MAX_PIXELS * 4 {
            return Err(Error::render("WebP input is outside the asset budget."));
        }
        if !(1..=100).contains(&quality) {
            return Err(Error::render("WebP quality must be 1 through 100."));
        }
        // Ownership transfer is essential at 64 MP: from_u8 keeps this Vec, so
        // there is only one 256 MB RGBA allocation rather than an original+clone.
        let image = craft_image_codecs::Image::from_u8(
            raster.width,
            raster.height,
            craft_image_codecs::ChannelLayout::Rgba,
            raster.rgba,
        )
        .map_err(|_| Error::render("Could not prepare WebP pixels."))?;
        let options = craft_image_codecs::EncodeOptions {
            webp_lossless: false,
            webp_quality: quality,
            ..Default::default()
        };
        let bytes = craft_image_codecs::encode(&image, craft_image_codecs::Format::WebP, &options)
            .map_err(|_| Error::render("Could not encode quality-90 WebP."))?;
        checkpoint(control)?;
        if bytes.len() > 300_000_000 {
            return Err(Error::render("Encoded WebP exceeds the output budget."));
        }
        for chunk in bytes.chunks(65536) {
            checkpoint(control)?;
            output
                .write_all(chunk)
                .map_err(|_| export_error(control, "Could not write encoded WebP."))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn codec_image_retains_the_owned_pixel_allocation() {
        let pixels = vec![17, 34, 51, 68, 85, 102, 119, 136];
        let pointer = pixels.as_ptr();
        let image = craft_image_codecs::Image::from_u8(
            2,
            1,
            craft_image_codecs::ChannelLayout::Rgba,
            pixels,
        )
        .unwrap();
        assert_eq!(image.data().as_ptr(), pointer);
        assert_eq!(image.data(), &[17, 34, 51, 68, 85, 102, 119, 136]);
    }
}
