use std::fmt::Display;


use crate::surface::Surface;

pub struct GraphicsContext {
    pub (crate) instance: wgpu::Instance,
    pub (crate) adapter: wgpu::Adapter,
    pub (crate) device: wgpu::Device,
    pub (crate) queue: wgpu::Queue,
}

impl GraphicsContext {
    pub(crate) async fn with_surface(instance: wgpu::Instance, surface: &Surface) -> Result<Self, GraphicsContextCreationError> {
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface.surface),
            apply_limit_buckets: false,
        }).await?;

        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("Nova GFX Device Descriptor"),
            required_features: Default::default(),
            required_limits: adapter.limits(),
            default_queue: wgpu::QueueDescriptor {
                label: Some("Nova Queue"),
            },
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: Default::default(),
            trace: wgpu::Trace::Off,
        }).await?;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }
}

#[derive(Debug)]
pub enum GraphicsContextCreationError {
    AdapterRequestError(wgpu::RequestAdapterError),
    DeviceRequestError(wgpu::RequestDeviceError),
}

impl std::error::Error for GraphicsContextCreationError {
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

impl Display for GraphicsContextCreationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<wgpu::RequestAdapterError> for GraphicsContextCreationError {
    fn from(value: wgpu::RequestAdapterError) -> Self {
        Self::AdapterRequestError(value)
    }
}

impl From<wgpu::RequestDeviceError> for GraphicsContextCreationError {
    fn from(value: wgpu::RequestDeviceError) -> Self {
        Self::DeviceRequestError(value)
    }
}