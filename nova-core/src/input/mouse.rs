use std::collections::HashMap;

use crate::{events::{Event, EventsQueue}, input::ButtonState};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl TryFrom<winit::event::MouseButton> for MouseButton {
    type Error = ();

    fn try_from(value: winit::event::MouseButton) -> Result<Self, Self::Error> {
        match value {
            winit::event::MouseButton::Left => Ok(Self::Left),
            winit::event::MouseButton::Right => Ok(Self::Right),
            winit::event::MouseButton::Middle => Ok(Self::Middle),
            _ => Err(())
        }
    }
}

pub struct Mouse {
    position: (f64, f64),
    delta: (f64, f64),
    wheel_scroll: (f64, f64),
    buttons: HashMap<MouseButton, ButtonState>,
}

impl Mouse {
    pub(crate) fn new() -> Self {
        Self {
            position: (0.0, 0.0),
            delta: (0.0, 0.0),
            wheel_scroll: (0.0, 0.0),
            buttons: HashMap::new(),
        }
    }

    pub fn position(&self) -> (f64, f64) {
        self.position
    }

    pub fn move_delta(&self) -> (f64, f64) {
        self.delta
    }

    pub fn scroll_delta(&self) -> (f64, f64) {
        self.wheel_scroll
    }

    pub fn is_pressed(&self, button: MouseButton) -> bool {
        self.buttons.get(&button).is_some_and(|state| matches!(state, ButtonState::Pressed))
    }

    pub fn is_released(&self, button: MouseButton) -> bool {
        self.buttons.get(&button).is_some_and(|state| matches!(state, ButtonState::Released))
    }

    pub(crate) fn update(&mut self, events: &EventsQueue) {
        self.buttons.retain(|_, state| matches!(state, ButtonState::Pressed));
        self.wheel_scroll = (0.0, 0.0);
        self.delta = (0.0, 0.0);

        for event in events.iter() {
            match event {
                Event::CursorMoved(x, y) => {
                    let (curr_x, curr_y) = self.position;
                    let (delta_x, delta_y) = (*x - curr_x, *y - curr_y);
                    let (curr_delta_x, curr_delta_y) = self.delta;
                    self.delta = (curr_delta_x + delta_x, curr_delta_y + delta_y);
                    self.position = (*x, *y);
                },
                Event::MouseWheel(x, y) => {
                    let (dx, dy) = self.wheel_scroll;
                    self.wheel_scroll = (*x + dx, *y + dy)
                },
                Event::MouseInput { button, state } => {
                    self.buttons.insert(*button, *state);
                },
                _ => ()
            }
        }
    }
}