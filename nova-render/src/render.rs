use std::sync::Arc;

use nova_core::{error::UserError, events::{Event, EventsQueue}, task::Task, window::Window};

use crate::{context::GraphicsContext, surface::Surface};

pub struct RendererTask {
}

impl RendererTask {
    pub fn new() -> Self {
        Self {}
    }

    fn handle_resize_event(&self, events: &EventsQueue, ctx: &mut RendererContext) {

        for event in events.iter() {
            if let Event::Resized { physical_size: (width, height), .. } = event {
                ctx.surface.resize(&ctx.gfx, *width, *height);
            }
        }
    }
}

impl Task for RendererTask {
    fn run(&mut self, events: &nova_core::events::EventsQueue, resources: &mut nova_core::resources::Resources) {
        let ctx = resources.get_mut::<RendererContext>().unwrap();

        self.handle_resize_event(events, ctx);

        let frame = match ctx.surface.frame(&ctx.gfx) {
            Some(frame) => frame,
            None => return,
        };

        let mut encoder = ctx.gfx.device.create_command_encoder(&Default::default());
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render pass"),
            color_attachments: &[
                Some(wgpu::RenderPassColorAttachment {
                    view: &frame.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::GREEN),
                        store: wgpu::StoreOp::Store,
                    },
                })
            ],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        ctx.gfx.queue.submit([encoder.finish()]);
        frame.present(&ctx.gfx);

    }  
}

pub struct RendererContext {
    pub(crate) gfx: GraphicsContext,
    pub(crate) surface: Surface
}

impl RendererContext {
    pub(crate) fn new_with_window(window: Arc<dyn Window>, width: u32, height: u32) -> Result<Self, UserError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let mut surface = Surface::new(&instance, window, width, height)?;
        let ctx = pollster::block_on(GraphicsContext::with_surface(instance, &surface))?;
        surface.configure_surface(&ctx);

        Ok(Self {
            gfx: ctx,
            surface,
        })
    }
}