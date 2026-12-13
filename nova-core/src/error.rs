use winit::error::{EventLoopError, OsError};

#[derive(Debug)]
pub enum AppError {
    EventLoopError(EventLoopError),
    OsError(OsError),
}

impl From<EventLoopError> for AppError {
    fn from(value: EventLoopError) -> Self {
        Self::EventLoopError(value)
    }
}

impl From<OsError> for AppError {
    fn from(value: OsError) -> Self {
        Self::OsError(value)
    }
}