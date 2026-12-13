use crate::{events::EventsQueue, resources::Resources};

pub trait Task {
    fn run(&mut self, events: &EventsQueue, resources: &mut Resources);
}

impl<F> Task for F 
where
    F: FnMut(&EventsQueue, &mut Resources)
{
    fn run(&mut self, events: &EventsQueue, resources: &mut Resources) {
        (self)(events, resources);
    }
}

pub trait AppExitHandler {
    fn run(&mut self, resources: &mut Resources) -> bool;
}

impl<F> AppExitHandler for F 
where
    F: FnMut(&mut Resources) -> bool
{
    fn run(&mut self, resources: &mut Resources) -> bool {
        (self)(resources)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TaskSchedule {
    Startup,
    Update,
    PostUpdate,
    Shutdown,
}