use crate::render::{Color, FontSize};
use serde::Deserialize;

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
            root: generated_tree(),
        }
    }
}

fn generated_tree() -> Node {
    let generated: GeneratedNode = serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/frontend-ir.json"
    )))
    .expect("generated frontend IR must be valid JSON");

    generated.into_node()
}

#[derive(Deserialize)]
struct GeneratedNode {
    #[serde(rename = "type")]
    node_type: String,
    #[serde(default)]
    style: GeneratedStyle,
    #[serde(default)]
    children: Vec<GeneratedNode>,
    value: Option<String>,
    label: Option<String>,
    command: Option<String>,
    payload: Option<String>,
}

#[derive(Default, Deserialize)]
struct GeneratedStyle {
    background: Option<String>,
    foreground: Option<String>,
    padding: Option<f32>,
    #[serde(rename = "minHeight")]
    min_height: Option<f32>,
    #[serde(rename = "fontSize")]
    font_size: Option<String>,
}

impl GeneratedNode {
    fn into_node(self) -> Node {
        let style = self.style.into_style();

        match self.node_type.as_str() {
            "view" => Node::view(style, self.children.into_iter().map(Self::into_node).collect()),
            "text" => {
                let value = leak_string(self.value.expect("text nodes require a value"));
                Node::text(value, style)
            }
            "button" => Node::button(
                leak_string(self.label.expect("button nodes require a label")),
                leak_string(self.command.expect("button nodes require a command")),
                leak_string(self.payload.unwrap_or_else(|| "{}".to_string())),
                style,
            ),
            other => panic!("unsupported generated node type: {other}"),
        }
    }
}

impl GeneratedStyle {
    fn into_style(self) -> Style {
        Style {
            background: self
                .background
                .as_deref()
                .map(parse_hex_color)
                .unwrap_or_else(|| Color::rgb(0.0, 0.0, 0.0)),
            foreground: self
                .foreground
                .as_deref()
                .map(parse_hex_color)
                .unwrap_or_else(|| Color::rgb(0.94, 0.95, 0.97)),
            padding: self.padding.unwrap_or(0.0),
            min_height: self.min_height.unwrap_or(0.0),
            font_size: parse_font_size(self.font_size.as_deref()),
        }
    }
}

fn parse_hex_color(value: &str) -> Color {
    let normalized = value.trim().trim_start_matches('#');
    assert!(normalized.len() == 6, "expected #RRGGBB color, got {value}");

    let channel = |range: std::ops::Range<usize>| -> f32 {
        let component = u8::from_str_radix(&normalized[range], 16)
            .unwrap_or_else(|_| panic!("invalid hex color component in {value}"));
        f32::from(component) / 255.0
    };

    Color::rgb(channel(0..2), channel(2..4), channel(4..6))
}

fn parse_font_size(value: Option<&str>) -> FontSize {
    match value.unwrap_or("body") {
        "caption" => FontSize::Caption,
        "body" => FontSize::Body,
        "title" => FontSize::Title,
        other => panic!("unsupported generated font size: {other}"),
    }
}

fn leak_string(value: String) -> &'static str {
    Box::leak(value.into_boxed_str())
}
