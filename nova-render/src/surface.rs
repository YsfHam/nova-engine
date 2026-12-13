use std::{fmt::Display, sync::Arc};

use nova_core::window::Window;

use crate::context::GraphicsContext;


pub(crate) struct Surface {
    pub(crate) surface: wgpu::Surface<'static>,
    config: Option<wgpu::SurfaceConfiguration>,
    target: Arc<dyn Window>,
    width: u32,
    height: u32
}

impl Surface {
    pub(crate) fn new(instance: &wgpu::Instance, target: Arc<dyn Window>, width: u32, height: u32) -> Result<Self, SurfaceCreationError>  {
        let surface = instance.create_surface(target.clone())?;

        Ok(Self {
            surface,
            config: None,
            target,
            width,
            height
        })
    }

    pub(crate) fn configure_surface(&mut self, ctx: &GraphicsContext) {
        if self.config.is_some() {
            return;
        }
        let caps = self.surface.get_capabilities(&ctx.adapter);

        let format = caps.formats
            .iter()
            .find(|format| format.has_srgb_suffix())
            .unwrap_or(&caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: *format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: self.width,
            height: self.height,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };

        self.surface.configure(&ctx.device, &config);
        self.config = Some(config);
    }


    pub(crate) fn resize(&mut self, ctx: &GraphicsContext, width: u32, height: u32) {
        let resize = width > 0 && height > 0 && (width != self.width || height != self.height);
        if resize {
            self.width = width;
            self.height = height;
            if let Some(config) = self.config.as_mut() {
                config.width = width;
                config.height = height;
                self.surface.configure(&ctx.device, config);
            }
        }
    }

    pub(crate) fn frame(&mut self, ctx: &GraphicsContext) -> Option<Frame> {
        let current_texture = self.surface.get_current_texture();
        match current_texture {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => Some(Frame::new(surface_texture)),
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => Some(Frame::new(surface_texture)),
            wgpu::CurrentSurfaceTexture::Timeout => None,
            wgpu::CurrentSurfaceTexture::Occluded => None,
            wgpu::CurrentSurfaceTexture::Outdated => {
                if let Some(config) = self.config.as_ref() {
                    self.surface.configure(&ctx.device, config);
                    None
                }
                else {
                    None
                }
            },
            wgpu::CurrentSurfaceTexture::Lost => panic!("Lost device"),
            wgpu::CurrentSurfaceTexture::Validation => None,
        }
    }
}


pub struct Frame {
    texture: wgpu::SurfaceTexture,
    pub(crate) view: wgpu::TextureView,
}

impl Frame {
    fn new(texture: wgpu::SurfaceTexture) -> Self {
        let view = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("Nova Surface Texture"),
            ..Default::default()
        });

        Self {
            texture,
            view
        }
    }

    pub(crate) fn present(self, ctx: &GraphicsContext) {
        ctx.queue.present(self.texture);
    }
}

#[derive(Debug)]
pub struct SurfaceCreationError {
    inner: wgpu::CreateSurfaceError,
}

impl std::error::Error for SurfaceCreationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
    }
}

impl Display for SurfaceCreationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.inner)
    }
}

impl From<wgpu::CreateSurfaceError> for SurfaceCreationError {
    fn from(value: wgpu::CreateSurfaceError) -> Self {
        Self {inner: value}
    }
}