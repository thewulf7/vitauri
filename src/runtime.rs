use std::env;
use std::collections::BTreeMap;
use std::fmt;

use crate::frontend::FrontendBundle;
use crate::frontend::{Node, NodeKind};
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
        let frame_limit = default_frame_limit();
        let mut rendered_frames = 0_u64;

        loop {
            if let Some(limit) = frame_limit
                && rendered_frames >= limit
            {
                break;
            }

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
                if let Some(action) = first_button_action(&self.frontend.root) {
                    if let Some(handler) = self.commands.get(action.command) {
                        println!("ipc {} -> {}", action.command, handler(action.payload));
                    } else {
                        println!("ipc {} -> missing handler", action.command);
                    }
                }
            }

            rendered_frames += 1;
        }

        Ok(())
    }
}

struct ButtonAction<'a> {
    command: &'a str,
    payload: &'a str,
}

fn first_button_action(node: &Node) -> Option<ButtonAction<'_>> {
    match &node.kind {
        NodeKind::Button {
            command,
            payload,
            ..
        } => Some(ButtonAction { command, payload }),
        NodeKind::View => node.children.iter().find_map(first_button_action),
        NodeKind::Text(_) => None,
    }
}

fn default_frame_limit() -> Option<u64> {
    if let Some(raw_value) = env::var_os("VITAURI_FRAME_LIMIT") {
        let parsed = raw_value
            .to_string_lossy()
            .parse::<u64>()
            .unwrap_or_default();

        return if parsed == 0 { None } else { Some(parsed) };
    }

    if cfg!(target_os = "vita") {
        None
    } else {
        Some(3)
    }
}
