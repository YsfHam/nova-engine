use nova_core::{app::{App, AppApi}, error::AppError, events::EventsQueue, input::{keyboard::{Key, Keyboard}, mouse::Mouse}, resources::Resources, task::TaskSchedule};

fn log_devices_input(_: &EventsQueue, resources: &mut Resources) {
    let mouse = resources.get::<Mouse>().expect("Mouse is missing");
    let keyboard = resources.get::<Keyboard>().expect("Keyboard is missing");
    if keyboard.is_pressed(Key::L) {
        println!("mouse pos {:?}", mouse.position());
    }

    if keyboard.is_released("A") {
        println!("Releasing A");
    }

    if keyboard.is_released(Key::Escape) {
        resources.get_mut::<AppApi>().unwrap().quit();
    }
}

fn main() -> Result<(), AppError> {
    App::new()
    .add_task(TaskSchedule::Update, log_devices_input)
    .run()
}