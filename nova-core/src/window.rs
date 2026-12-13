use std::sync::Arc;

use winit::{event_loop::ActiveEventLoop, window::Window};

use crate::error::AppError;

pub struct WindowApi {
    window: Arc<Window>,

}

impl WindowApi {
    pub(crate) fn new(event_loop: &ActiveEventLoop) -> Result<Self, AppError> {
        let window = event_loop.create_window(Window::default_attributes())?;
        let window = Arc::new(window);

        Ok(Self {
            window,
        })
    }

    pub fn size(&self) -> (u32, u32) {
        let logical_size = self.window.inner_size().to_logical(self.window.scale_factor());
        (logical_size.width, logical_size.height)
    }

    pub(crate) fn scale_factor(&self) -> f64 {
        self.window.scale_factor()
    }

    pub(crate) fn request_redraw(&self) {
        self.window.request_redraw();
    }
}