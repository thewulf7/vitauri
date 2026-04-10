use std::collections::BTreeMap;
use std::fmt;

use crate::frontend::FrontendBundle;
use crate::platform::{HostPlatform, Platform};
use crate::render::{LayoutBox, compose_draw_list};

pub type CommandHandler = fn(&str) -> String;

#[derive(Debug)]
pub enum RuntimeError {
    MissingEntrypoint(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingEntrypoint(path) => write!(f, "missing embedded entrypoint asset: {path}"),
        }
    }
}

pub struct App {
    title: String,
    frontend: FrontendBundle,
    commands: BTreeMap<&'static str, CommandHandler>,
}

impl App {
    pub fn new(title: impl Into<String>, frontend: FrontendBundle) -> Self {
        Self {
            title: title.into(),
            frontend,
            commands: BTreeMap::new(),
        }
    }

    pub fn register_command(mut self, name: &'static str, handler: CommandHandler) -> Self {
        self.commands.insert(name, handler);
        self
    }

    pub fn run(self) -> Result<(), RuntimeError> {
        let Some(entrypoint) = self
            .frontend
            .assets
            .iter()
            .find(|asset| asset.path == self.frontend.entrypoint)
        else {
            return Err(RuntimeError::MissingEntrypoint(
                self.frontend.entrypoint.to_string(),
            ));
        };

        println!(
            "launching {} with {} embedded frontend bytes",
            self.title,
            entrypoint.bytes.len()
        );

        let mut platform = HostPlatform::new();
        let (width, height) = platform.viewport();

        for _ in 0..3 {
            let input = platform.next_frame();
            let draw_list = compose_draw_list(
                &self.frontend.root,
                LayoutBox {
                    x: 0.0,
                    y: 0.0,
                    width,
                    height,
                },
            );
            platform.present(draw_list.commands());

            if input.cross_pressed {
                for (name, handler) in &self.commands {
                    println!("ipc {name} -> {}", handler("{}"));
                }
            }
        }

        Ok(())
    }
}
