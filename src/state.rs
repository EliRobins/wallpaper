use image::RgbImage;

#[derive(Clone, Debug, Hash, PartialEq, Eq, Default)]
pub struct State {
    pub wallpaper: RgbImage,
}

impl State {
    pub fn new(wallpaper: RgbImage) -> Self {
        Self {
            wallpaper,
        }
    }
}
