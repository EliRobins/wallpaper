#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss)]

use wayland_client::{Pixels, Color};
use image::RgbImage;
use crate::config;

/// Gets the pixel at coordinates with an offset which gets safely subtracted.
/// If the coordinates are out of bounds, this returns `config::DEFAULT_BACKGROUND`.
fn get_pixel_checked((x, y): (u32, u32), (offset_x, offset_y): (u32, u32), img: &RgbImage) -> (u8, u8, u8) {
    if offset_x <= x && x < img.width() + offset_x && offset_y <= y && y < img.height() + offset_y {
        // If the coordinates are in bounds, get the pixel there
        let img_pixel = img.get_pixel(x - offset_x, y - offset_y);
        (img_pixel[0], img_pixel[1], img_pixel[2])
    } else {
        // If the coordinates are out of bounds, return the default background
        config::DEFAULT_BACKGROUND
    }
}

/// Draws an image to a pixel buffer.
/// # Arguments
///
/// * `pixels` - The pixel buffer to draw the imgae onto.
/// * `img` - The image to draw onto the pixel buffer, as an `RgbImage`.
pub fn draw_image(pixels: &mut Pixels, img: &RgbImage) {
    use image::imageops::{FilterType, resize};

    if config::STRETCH_IMAGE {
        let resized_img = resize(img, pixels.width() as u32, pixels.height() as u32, FilterType::Gaussian);

        for x in 0 .. pixels.width() {
            for y in 0 .. pixels.height() {
                let img_pixel = resized_img.get_pixel(x as u32, y as u32);
                let (pixel_red, pixel_green, pixel_blue) = (img_pixel[0], img_pixel[1], img_pixel[2]);

                let pixel_color = Color::new(pixel_red, pixel_green, pixel_blue, config::BACKGROUND_OPACITY);

                pixels.set(x, y, pixel_color);
            }
        }
    } else {
        let scale_x = pixels.width() as f32 / img.width() as f32;
        let scale_y = pixels.height() as f32 / img.height() as f32;

        let scale = f32::min(scale_x, scale_y);

        let width = (img.width() as f32 * scale) as u32;
        let height = (img.height() as f32 * scale) as u32;

        let resized_img = resize(img, width, height, FilterType::Gaussian);

        let offset_x = (pixels.width() as u32 - resized_img.width()) / 2;
        let offset_y = (pixels.height() as u32 - resized_img.height()) / 2;

        for x in 0 .. pixels.width() {
            for y in 0 .. pixels.height() {
                let (pixel_red, pixel_green, pixel_blue) = get_pixel_checked((x as u32, y as u32), (offset_x, offset_y), &resized_img);

                let pixel_color = Color::new(pixel_red, pixel_green, pixel_blue, config::BACKGROUND_OPACITY);

                pixels.set(x, y, pixel_color);
            }
        }
    }
}
