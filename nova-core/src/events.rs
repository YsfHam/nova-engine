use winit::{event::WindowEvent, keyboard::{Key::Character, SmolStr}};

use crate::{events::Event::MouseWheel, input::{ButtonState, keyboard::Key, mouse::MouseButton}};

pub enum Event {
    CursorMoved(f64, f64),
    MouseWheel(f64, f64),
    MouseInput{ button: MouseButton, state: ButtonState },
    Resized { logical_size: (u32, u32), physical_size: (u32, u32) },
    KeyboardInput { key: Option<Key>, key_str: Option<SmolStr>, state: ButtonState }
}

impl Event {
    pub(crate) fn from_window_event(event: WindowEvent, scale_factor: f64) -> Option<Self> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let logical_pos = position.to_logical(scale_factor);
                Some(Self::CursorMoved(logical_pos.x, logical_pos.y))
            }

            WindowEvent::MouseWheel { delta, .. } => {
                match delta {
                    winit::event::MouseScrollDelta::LineDelta(x, y) => Some(Self::MouseWheel(x as f64, y as f64)),
                    winit::event::MouseScrollDelta::PixelDelta(physical_position) => {
                        let logical_pos = physical_position.to_logical(scale_factor);
                        Some(MouseWheel(logical_pos.x, logical_pos.y))
                    },
                }
            }

            WindowEvent::MouseInput { button, state, .. } => {
                Some(Self::MouseInput {
                    button: button.try_into().ok()?,
                    state: state.into()
                })
            }

            WindowEvent::Resized(size) => {
                let logical_size = size.to_logical(scale_factor);
                Some(Self::Resized {
                    logical_size: (logical_size.width, logical_size.height),
                    physical_size: (size.width, size.height)
                })
            }

            WindowEvent::KeyboardInput { event, .. } => {
                let key_str = if let Character(c) = &event.logical_key {
                    Some(c.clone())
                }
                else { None };
                Some(Self::KeyboardInput { key: event.logical_key.try_into().ok(), key_str, state: event.state.into() })
            },
            _ => None
        }
    }
}


pub struct EventsQueue {
    events: Vec<Event>,
}

impl EventsQueue {
    pub(crate) fn new() -> Self {
        Self {
            events: vec![]
        }
    }

    pub(crate) fn publish_event(&mut self, event: Event) {
        self.events.push(event);
    }

    pub(crate) fn clear_events(&mut self) {
        self.events.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &Event> {
        self.events.iter()
    }
}