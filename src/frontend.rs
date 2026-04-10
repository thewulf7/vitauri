use crate::render::{Color, FontSize};

#[derive(Clone, Copy, Debug)]
pub struct Asset {
    pub path: &'static str,
    pub bytes: &'static [u8],
}

#[derive(Clone, Debug)]
pub struct FrontendBundle {
    pub entrypoint: &'static str,
    pub assets: &'static [Asset],
    pub root: Node,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub style: Style,
    pub children: Vec<Node>,
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    View,
    Text(&'static str),
    Button {
        label: &'static str,
        command: &'static str,
        payload: &'static str,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub background: Color,
    pub foreground: Color,
    pub padding: f32,
    pub min_height: f32,
    pub font_size: FontSize,
}

impl Style {
    pub const fn panel(background: Color) -> Self {
        Self {
            background,
            foreground: Color::rgb(0.94, 0.95, 0.97),
            padding: 18.0,
            min_height: 72.0,
            font_size: FontSize::Body,
        }
    }
}

impl Node {
    pub fn view(style: Style, children: Vec<Node>) -> Self {
        Self {
            kind: NodeKind::View,
            style,
            children,
        }
    }

    pub fn text(content: &'static str, style: Style) -> Self {
        Self {
            kind: NodeKind::Text(content),
            style,
            children: Vec::new(),
        }
    }

    pub fn button(
        label: &'static str,
        command: &'static str,
        payload: &'static str,
        style: Style,
    ) -> Self {
        Self {
            kind: NodeKind::Button {
                label,
                command,
                payload,
            },
            style,
            children: Vec::new(),
        }
    }
}

pub struct DemoFrontend;

impl DemoFrontend {
    pub fn bundle() -> FrontendBundle {
        FrontendBundle {
            entrypoint: "frontend/app.tsx",
            assets: &[
                Asset {
                    path: "frontend/app.tsx",
                    bytes: include_bytes!("../static/frontend/app.tsx"),
                },
                Asset {
                    path: "frontend/vitauri-runtime.js",
                    bytes: include_bytes!("../static/frontend/vitauri-runtime.js"),
                },
            ],
            root: demo_tree(),
        }
    }
}

fn demo_tree() -> Node {
    let chrome = Style {
        background: Color::rgb(0.09, 0.12, 0.17),
        foreground: Color::rgb(0.95, 0.97, 0.98),
        padding: 24.0,
        min_height: 544.0,
        font_size: FontSize::Body,
    };
    let hero = Style {
        background: Color::rgb(0.16, 0.22, 0.30),
        foreground: Color::rgb(0.97, 0.98, 0.99),
        padding: 20.0,
        min_height: 140.0,
        font_size: FontSize::Title,
    };
    let panel = Style::panel(Color::rgb(0.13, 0.18, 0.24));
    let accent = Style {
        background: Color::rgb(0.83, 0.34, 0.19),
        foreground: Color::rgb(1.0, 0.97, 0.94),
        padding: 18.0,
        min_height: 84.0,
        font_size: FontSize::Body,
    };

    Node::view(
        chrome,
        vec![
            Node::view(
                hero,
                vec![
                    Node::text("Vitauri", hero),
                    Node::text(
                        "A tiny Tauri-style shell for PS Vita React-like canvas apps.",
                        Style {
                            font_size: FontSize::Body,
                            min_height: 52.0,
                            ..hero
                        },
                    ),
                ],
            ),
            Node::view(
                panel,
                vec![
                    Node::text("Frontend bundle", panel),
                    Node::text(
                        "Embedded TS assets are treated like a Tauri frontend payload, but rendered by Rust through an immediate-mode draw list.",
                        Style {
                            min_height: 96.0,
                            ..panel
                        },
                    ),
                ],
            ),
            Node::view(
                panel,
                vec![
                    Node::text("60 FPS loop", panel),
                    Node::text(
                        "The host fallback simulates a Vita frame pump at 16.67 ms. The Vita target can swap in a real renderer and controller polling backend.",
                        Style {
                            min_height: 96.0,
                            ..panel
                        },
                    ),
                ],
            ),
            Node::button("Run IPC ping", "system:ping", "{}", accent),
        ],
    )
}
