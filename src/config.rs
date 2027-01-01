use wayland_client::layer_surface::{Anchor, Layer, Margins};

pub const ANCHOR: Anchor = Anchor::All;
pub const LAYER: Layer = Layer::Background;
pub const MARGINS: Margins = Margins { top: 0, right: 0, left: 0, bottom: 0 };

pub const STRETCH_IMAGE: bool = true;

pub const BACKGROUND_OPACITY: u8 = 255;
pub const DEFAULT_BACKGROUND: (u8, u8, u8) = (0, 0, 0);
