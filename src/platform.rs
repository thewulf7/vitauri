use std::thread;
use std::time::{Duration, Instant};

use crate::render::{Canvas, DrawCommand};

#[derive(Clone, Copy, Debug, Default)]
pub struct InputState {
    pub cross_pressed: bool,
    pub circle_pressed: bool,
    pub up_pressed: bool,
    pub down_pressed: bool,
    pub touch_active: bool,
}

pub trait Platform {
    fn viewport(&self) -> (f32, f32);
    fn next_frame(&mut self) -> InputState;
    fn present(&mut self, commands: &[DrawCommand]);
}

pub struct HostPlatform {
    frame_budget: Duration,
    last_frame: Instant,
    frame_index: u64,
}

impl HostPlatform {
    pub fn new() -> Self {
        Self {
            frame_budget: Duration::from_micros(16_667),
            last_frame: Instant::now(),
            frame_index: 0,
        }
    }
}

impl Default for HostPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl Platform for HostPlatform {
    fn viewport(&self) -> (f32, f32) {
        (960.0, 544.0)
    }

    fn next_frame(&mut self) -> InputState {
        let elapsed = self.last_frame.elapsed();
        if elapsed < self.frame_budget {
            thread::sleep(self.frame_budget - elapsed);
        }

        self.last_frame = Instant::now();
        self.frame_index += 1;

        InputState {
            down_pressed: self.frame_index == 2,
            cross_pressed: self.frame_index == 3,
            ..InputState::default()
        }
    }

    fn present(&mut self, commands: &[DrawCommand]) {
        let filled = commands
            .iter()
            .filter(|command| matches!(command, DrawCommand::FillRect { .. }))
            .count();
        let text = commands
            .iter()
            .filter(|command| matches!(command, DrawCommand::Text { .. }))
            .count();

        println!(
            "frame {:02}: {} draw commands ({} quads, {} labels)",
            self.frame_index,
            commands.len(),
            filled,
            text
        );
    }
}

impl Canvas for HostPlatform {
    fn render(&mut self, commands: &[DrawCommand]) {
        self.present(commands);
    }
}
