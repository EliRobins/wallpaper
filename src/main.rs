mod config;
mod state;
mod drawing;
mod parsing;

use state::State;
use wayland_client::Pixels;
use std::{
    process::ExitCode,
    env,
};

fn render_pixels(pixels: &mut Pixels, state: &mut State) {
    drawing::draw_image(pixels, &state.wallpaper);
}

fn main() -> ExitCode {
    use wayland_client::{
        ClientState, SurfaceConfig, RoleConfig,
        layer_surface::{Interactivity, ExclusiveZone},
    };
    use parsing::{parse_image_path, Error};

    let mut args = env::args();
    // Skip the first argument (the path to our program)
    let _ = args.next();

    // Get the path to the wallpaper provided by the user
    let Some(path) = args.next() else {
        eprintln!("Error: please provide a path to the wallpaper");
        return ExitCode::from(1);
    };

    // Parse the inputted wallpaper as an image
    let wallpaper = match parse_image_path(&path) {
        Ok(img) => img,
        Err(err) => {
            eprintln!("Error: {err}");
            match err {
                Error::InvalidPath => return ExitCode::from(2),
                Error::InvalidImageFormat => return ExitCode::from(3),
                Error::UnableToDecode => return ExitCode::from(4),
            }
        }
    };

    // Create a new state that stores the wallpaper so we don't constantly have to parse it again
    let mut state = State::new(wallpaper);

    let config = SurfaceConfig {
        width: 0, height: 0,
        role_config: RoleConfig::LayerSurface {
            anchor: config::ANCHOR,
            layer: config::LAYER,
            margins: config::MARGINS,
            interactivity: Interactivity::None,
            exclusive_zone: ExclusiveZone::NoMove,
        }
    };

    let mut client_state = ClientState::new(&mut state, &config, render_pixels);

    while client_state.display_dispatch() {
        if client_state.should_close() {
            break;
        }
    }

    // Exit sucessfully
    ExitCode::from(0)
}
