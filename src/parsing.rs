use image::{RgbImage, ImageReader};
use std::{fmt, error};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidPath,
    InvalidImageFormat,
    UnableToDecode,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let error_msg = match self {
            Error::InvalidPath => "invalid path",
            Error::InvalidImageFormat => "invalid image format",
            Error::UnableToDecode => "unable to decode image",
        };

        write!(f, "{error_msg}")
    }
}

// A good trait to implement for errors in general
impl error::Error for Error {}

/// Parses an image path and outputs either `RgbImage` or an `Error`.
/// # Arguments
///
/// * `path` - The path to the image to process.
/// # Returns
///
/// * `Result<RgbImage, Error>` - The parsed image on sucess or a descriptive
///   error on failure.
pub fn parse_image_path(path: &str) -> Result<RgbImage, Error> {
    let img = ImageReader::open(path).map_err(|_| Error::InvalidPath)?
        .with_guessed_format().map_err(|_| Error::InvalidImageFormat)?
        .decode().map_err(|_| Error::UnableToDecode)?
        .into_rgb8();
    Ok(img)
}
