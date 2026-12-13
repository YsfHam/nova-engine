use std::collections::HashMap;

use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::{ActiveEventLoop, EventLoop}};

use crate::{error::{AppError, UserError}, events::{Event, EventsQueue}, input::{keyboard::Keyboard, mouse::Mouse}, resources::Resources, task::{AppExitHandler, IntoTask, Task, TaskSchedule}, time::Time, window::WindowApi};

pub struct AppApi {
    quit: bool,
    error: Option<AppError>
}

impl AppApi {

    fn new() -> Self {
        Self {
            quit: false,
            error: None
        }
    }

    pub fn quit(&mut self) {
        self.quit = true;
    }

    pub fn raise_error(&mut self, error: impl Into<UserError>) {
        self.error = Some(error.into().into());
    }
}


pub struct App {
    resources: Resources,
    events_queue: EventsQueue,
    on_exit_handler: Option<Box<dyn AppExitHandler>>,
    tasks: HashMap<TaskSchedule, Vec<Box<dyn Task>>>,
    running: bool,
    execution_error: Option<AppError>,
}

impl App {
    pub fn new() -> Self {
        Self {
            resources: Resources::new(),
            events_queue: EventsQueue::new(),
            on_exit_handler: None,
            tasks: HashMap::new(),
            running: false,
            execution_error: None,
        }
    }

    pub fn set_on_exit_handler(mut self, handler: impl AppExitHandler + 'static) -> Self {
        self.on_exit_handler = Some(Box::new(handler));
        self
    }

    pub fn add_task<M>(mut self, schedule: TaskSchedule, task: impl IntoTask<M>) -> Self {
        let task = Box::new(task.into_task());
        self.tasks.entry(schedule)
            .or_insert_with(|| vec![])
            .push(task);
        self
    }

    pub fn run(mut self) -> Result<(), AppError> {
        let event_loop = EventLoop::new()?;
        event_loop.run_app(&mut self)?;

        self.execution_error
        .map(|app_error| Err(app_error))
        .unwrap_or(Ok(()))
    }

    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<(), AppError> {
        self.running = true;
        let window_api = WindowApi::new(event_loop)?;
        self.resources.insert(window_api.clone());

        self.resources.insert(Mouse::new());
        self.resources.insert(Keyboard::new());

        self.resources.insert(Time::new());
        self.resources.insert(AppApi::new());

        self.run_scheduled_tasks(TaskSchedule::Startup);

        if self.process_status(event_loop) {
            window_api.show();
        }
        Ok(())
    }

    fn exit(&mut self, event_loop: &ActiveEventLoop) {
        let exit = 
            self
            .on_exit_handler
            .as_mut()
            .map(|handler| handler.run(&mut self.resources))
            .unwrap_or(true);
        if exit {
            event_loop.exit();
        }
    }

    fn run_scheduled_tasks(&mut self, schedule: TaskSchedule) {
        if let Some(tasks) = self.tasks.get_mut(&schedule) {
            for task in tasks {
                task.run(&self.events_queue, &mut self.resources);
            }
        }
    }

    fn update_input(&mut self) {
        self.resources.get_mut::<Mouse>().unwrap().update(&self.events_queue);
        self.resources.get_mut::<Keyboard>().unwrap().update(&self.events_queue);
    }

    fn process_status(&mut self, event_loop: &ActiveEventLoop) -> bool {
        let app_api = self.resources.get_mut::<AppApi>().unwrap();
        if let Some(error) = app_api.error.take() {
            self.execution_error = Some(error);
            event_loop.exit();
            false
        }
        else if app_api.quit {
            app_api.quit = false;
            self.exit(event_loop);
            false
        }
        else {
            true
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.running {
            return;
        }

        if let Err(e) = self.init(event_loop) {
            self.execution_error = Some(e);
            event_loop.exit();
        }
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.run_scheduled_tasks(TaskSchedule::Shutdown);
        self.process_status(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => self.exit(event_loop),
            WindowEvent::RedrawRequested => {
                self.update_input();
                self.resources.get_mut::<Time>().unwrap().new_epoch();
                self.run_scheduled_tasks(TaskSchedule::Update);
                self.run_scheduled_tasks(TaskSchedule::PostUpdate);
                self.events_queue.clear_events();
                let window = self.resources.get::<WindowApi>().unwrap();
                window.request_redraw();
                self.process_status(event_loop);
            }
            event => {
                let win_api = self.resources.get::<WindowApi>().unwrap();
                if let Some(event) = Event::from_window_event(event, win_api.scale_factor()) {
                    self.events_queue.publish_event(event);
                }
            }
        }
    }
}