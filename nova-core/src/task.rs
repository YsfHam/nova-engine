use std::marker::PhantomData;

use crate::{events::EventsQueue, resources::Resources};

pub trait IntoTask<Marker> {
    type Task: Task + 'static;

    fn into_task(self) -> Self::Task;
}

pub trait Task {
    fn run(&mut self, events: &EventsQueue, resources: &mut Resources);
}

pub trait EventResourcesTask {
    fn run(&mut self, events: &EventsQueue, resources: &Resources);
}

pub trait EventsTask {
    fn run(&mut self, events: &EventsQueue);
}

pub trait ResourcesMutTask {
    fn run(&mut self, resources: &mut Resources);
}

pub trait ResourcesTask {
    fn run(&mut self, resources: &Resources);
}

pub struct TaskAdapter<T, Marker> {
    inner: T,
    _marker: PhantomData<Marker>,
}

pub struct IsTask;
pub struct EvResTask;
pub struct EvTask;
pub struct ResMutTask;
pub struct ResTask;

impl<T: Task + 'static> IntoTask<IsTask> for T {
    type Task = T;

    fn into_task(self) -> Self::Task {
        self
    }
}

impl<T: EventResourcesTask> Task for TaskAdapter<T, EvResTask> {
    fn run(&mut self, events: &EventsQueue, resources: &mut Resources) {
        self.inner.run(events, resources);
    }
}

impl<T: EventResourcesTask + 'static> IntoTask<EvResTask> for T {
    type Task = TaskAdapter<T, EvResTask>;

    fn into_task(self) -> Self::Task {
        Self::Task {
            inner: self,
            _marker: PhantomData,
        }
    }
}

impl<T: EventsTask> Task for TaskAdapter<T, EvTask> {
    fn run(&mut self, events: &EventsQueue, _: &mut Resources) {
        self.inner.run(events);
    }
}

impl<T: EventsTask + 'static> IntoTask<EvTask> for T {
    type Task = TaskAdapter<T, EvTask>;

    fn into_task(self) -> Self::Task {
        Self::Task {
            inner: self,
            _marker: PhantomData,
        }
    }
}

impl<T: ResourcesMutTask> Task for TaskAdapter<T, ResMutTask> {
    fn run(&mut self, _: &EventsQueue, resources: &mut Resources) {
        self.inner.run(resources);
    }
}

impl<T: ResourcesMutTask + 'static> IntoTask<ResMutTask> for T {
    type Task = TaskAdapter<T, ResMutTask>;

    fn into_task(self) -> Self::Task {
        Self::Task {
            inner: self,
            _marker: PhantomData,
        }
    }
}

impl<T: ResourcesTask> Task for TaskAdapter<T, ResTask> {
    fn run(&mut self, _: &EventsQueue, resources: &mut Resources) {
        self.inner.run(resources);
    }
}

impl<T: ResourcesTask + 'static> IntoTask<ResTask> for T {
    type Task = TaskAdapter<T, ResTask>;

    fn into_task(self) -> Self::Task {
        Self::Task {
            inner: self,
            _marker: PhantomData,
        }
    }
}

impl<F> Task for F 
where
    F: FnMut(&EventsQueue, &mut Resources)
{
    fn run(&mut self, events: &EventsQueue, resources: &mut Resources) {
        (self)(events, resources);
    }
}

impl<F> EventsTask for F
where F: FnMut(&EventsQueue)

{
    fn run(&mut self, events: &EventsQueue) {
        (self)(events);
    }
}

impl<F> EventResourcesTask for F
where F: FnMut(&EventsQueue, &Resources)

{
    fn run(&mut self, events: &EventsQueue, resources: &Resources) {
        (self)(events, resources);
    }
}

impl<F> ResourcesMutTask for F
where F: FnMut(&mut Resources)
{
    fn run(&mut self, resources: &mut Resources) {
        (self)(resources)
    }
}

impl<F> ResourcesTask for F
where F: FnMut(&Resources)
{
    fn run(&mut self, resources: &Resources) {
        (self)(resources)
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