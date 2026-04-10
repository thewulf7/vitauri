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
        let mut focused_button = button_count(&self.frontend.root).checked_sub(1).map(|_| 0_usize);

        loop {
            if let Some(limit) = frame_limit
                && rendered_frames >= limit
            {
                break;
            }

            let input = platform.next_frame();
            focused_button = move_focus(focused_button, button_count(&self.frontend.root), input);
            let draw_list = compose_draw_list(
                &self.frontend.root,
                LayoutBox {
                    x: 0.0,
                    y: 0.0,
                    width,
                    height,
                },
                focused_button,
            );
            platform.present(draw_list.commands());

            if input.cross_pressed {
                if let Some(action) = button_action(&self.frontend.root, focused_button.unwrap_or(0)) {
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

fn button_action(node: &Node, index: usize) -> Option<ButtonAction<'_>> {
    let mut current_index = 0_usize;
    button_action_at(node, index, &mut current_index)
}

fn button_action_at<'a>(
    node: &'a Node,
    target_index: usize,
    current_index: &mut usize,
) -> Option<ButtonAction<'a>> {
    match &node.kind {
        NodeKind::Button {
            command,
            payload,
            ..
        } => {
            let matched = *current_index == target_index;
            *current_index += 1;
            matched.then_some(ButtonAction { command, payload })
        }
        NodeKind::View => node
            .children
            .iter()
            .find_map(|child| button_action_at(child, target_index, current_index)),
        NodeKind::Text(_) => None,
    }
}

fn button_count(node: &Node) -> usize {
    match &node.kind {
        NodeKind::Button { .. } => 1,
        NodeKind::View => node.children.iter().map(button_count).sum(),
        NodeKind::Text(_) => 0,
    }
}

fn move_focus(current: Option<usize>, button_count: usize, input: crate::platform::InputState) -> Option<usize> {
    if button_count == 0 {
        return None;
    }

    let current = current.unwrap_or(0).min(button_count - 1);

    if input.down_pressed {
        Some((current + 1) % button_count)
    } else if input.up_pressed {
        Some((current + button_count - 1) % button_count)
    } else {
        Some(current)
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
