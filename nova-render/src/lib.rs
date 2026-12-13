use nova_core::{app::AppApi, error::UserError, resources::Resources, window::WindowApi};

use crate::render::RendererContext;

pub mod context;
mod surface;
pub mod render;

pub fn init_renderer(resources: &mut Resources) {
    if let Err(e) = init_render_impl(resources) {
        let app_api = resources.get_mut::<AppApi>().unwrap();
        app_api.raise_error(e);
    }
}


fn init_render_impl(resources: &mut Resources) -> Result<(), UserError> {
    let window_api = resources.get::<WindowApi>().expect("WindowApi is missing");
    let (width, height) = window_api.physical_size();
    let window = window_api.window();
    let render_ctx = RendererContext::new_with_window(window, width, height)?;
    resources.insert(render_ctx);

    Ok(())
}