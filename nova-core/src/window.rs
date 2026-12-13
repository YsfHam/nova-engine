use std::sync::Arc;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::{event_loop::ActiveEventLoop};

use winit::window::Window as WinitWindow;

use crate::error::AppError;

#[derive(Clone)]
pub struct WindowApi {
    window: Arc<WinitWindow>,

}

impl WindowApi {
    pub(crate) fn new(event_loop: &ActiveEventLoop) -> Result<Self, AppError> {
        let window = event_loop.create_window(WinitWindow::default_attributes().with_visible(false))?;
        let window = Arc::new(window);

        Ok(Self {
            window,
        })
    }

    pub fn size(&self) -> (u32, u32) {
        let logical_size = self.window.inner_size().to_logical(self.window.scale_factor());
        (logical_size.width, logical_size.height)
    }

    pub fn physical_size(&self) -> (u32, u32) {
        let size = self.window.inner_size();
        (size.width, size.height)
    }

    pub fn window(&self) -> Arc<dyn Window> {
        self.window.clone()
    }

    pub fn hide(&self) {
        self.window.set_visible(false);
    }

    pub fn show(&self) {
        self.window.set_visible(true);
    }

    pub fn scale_factor(&self) -> f64 {
        self.window.scale_factor()
    }

    pub(crate) fn request_redraw(&self) {
        self.window.request_redraw();
    }
}



pub trait Window: HasWindowHandle + HasDisplayHandle + Send + Sync {
}

impl<T: HasWindowHandle + HasDisplayHandle + Send + Sync> Window for T {}