use std::error::Error;

use winit::error::{EventLoopError, OsError};

#[derive(Debug)]
pub struct UserError {
    pub error: Box<dyn Error>,
}

impl<E: Error + 'static> From<E> for UserError {
    fn from(value: E) -> Self {
        Self {
            error: Box::new(value)
        }
    }
}

#[derive(Debug)]
pub enum AppError {
    EventLoopError(EventLoopError),
    OsError(OsError),
    UserError(UserError),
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

impl From<UserError> for AppError {
    fn from(value: UserError) -> Self {
        Self::UserError(value)
    }
}