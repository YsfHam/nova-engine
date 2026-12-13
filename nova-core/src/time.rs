use std::time::{Duration, Instant};

pub struct Time {
    start: Instant,
    current_instant: Instant,
    dt: Duration,
}

impl Time {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            current_instant: Instant::now(),
            dt: Instant::now().elapsed()
        }
    }

    pub fn new_epoch(&mut self) {
        self.dt = self.current_instant.elapsed();
        self.current_instant = Instant::now();
    }

    pub fn total_time(&self) -> Duration {
        self.start.elapsed()
    }
}