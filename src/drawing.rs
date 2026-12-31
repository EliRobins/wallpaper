#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss)]

use wayland_client::{Pixels, Color};
use image::RgbImage;
use crate::config;

/// Draws an image to a pixel buffer.
/// # Arguments
///
/// * `pixels` - The pixel buffer to draw the imgae onto.
/// * `img` - The image to draw onto the pixel buffer, as an `RgbImage`.
pub fn draw_image(pixels: &mut Pixels, img: &RgbImage) {
    let scale_x = pixels.width() as f32 / img.width() as f32;
    let scale_y = pixels.height() as f32 / img.height() as f32;

    for (img_x, img_y, img_color) in img.enumerate_pixels() {
        let pixel_x = img_x as f32 * scale_x;
        let pixel_y = img_y as f32 * scale_y;

        let pixel_color = Color::new(img_color[0], img_color[1], img_color[2], config::BACKGROUND_OPACITY);

        pixels.set(pixel_x as usize, pixel_y as usize, pixel_color);
    }
}
