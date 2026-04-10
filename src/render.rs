use crate::frontend::{Node, NodeKind};

#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum FontSize {
    Caption,
    Body,
    Title,
}

impl FontSize {
    pub const fn pixels(self) -> f32 {
        match self {
            Self::Caption => 16.0,
            Self::Body => 22.0,
            Self::Title => 32.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub enum DrawCommand {
    Clear(Color),
    FillRect {
        rect: LayoutBox,
        color: Color,
    },
    Text {
        origin: (f32, f32),
        content: String,
        color: Color,
        size: FontSize,
    },
}

#[derive(Default, Debug)]
pub struct DrawList {
    commands: Vec<DrawCommand>,
}

impl DrawList {
    pub fn commands(&self) -> &[DrawCommand] {
        &self.commands
    }

    pub fn clear(&mut self, color: Color) {
        self.commands.push(DrawCommand::Clear(color));
    }

    pub fn fill_rect(&mut self, rect: LayoutBox, color: Color) {
        self.commands.push(DrawCommand::FillRect { rect, color });
    }

    pub fn text(
        &mut self,
        origin: (f32, f32),
        content: impl Into<String>,
        color: Color,
        size: FontSize,
    ) {
        self.commands.push(DrawCommand::Text {
            origin,
            content: content.into(),
            color,
            size,
        });
    }
}

pub trait Canvas {
    fn render(&mut self, commands: &[DrawCommand]);
}

pub fn compose_draw_list(root: &Node, viewport: LayoutBox) -> DrawList {
    let mut draw_list = DrawList::default();
    draw_list.clear(Color::rgb(0.05, 0.06, 0.08));
    let _ = layout_node(root, viewport, &mut draw_list);
    draw_list
}

fn layout_node(node: &Node, bounds: LayoutBox, draw_list: &mut DrawList) -> f32 {
    draw_list.fill_rect(bounds, node.style.background);

    match &node.kind {
        NodeKind::View => {
            let mut cursor_y = bounds.y + node.style.padding;
            let child_x = bounds.x + node.style.padding;
            let child_width = bounds.width - (node.style.padding * 2.0);

            for child in &node.children {
                let child_height = child
                    .style
                    .min_height
                    .max(child.style.font_size.pixels() + 16.0);
                let child_bounds = LayoutBox {
                    x: child_x,
                    y: cursor_y,
                    width: child_width,
                    height: child_height,
                };
                let consumed = layout_node(child, child_bounds, draw_list);
                cursor_y += consumed + 12.0;
            }

            (cursor_y - bounds.y).max(bounds.height)
        }
        NodeKind::Text(content) => {
            draw_list.text(
                (
                    bounds.x + node.style.padding,
                    bounds.y + node.style.padding + node.style.font_size.pixels(),
                ),
                *content,
                node.style.foreground,
                node.style.font_size,
            );
            bounds.height
        }
        NodeKind::Button {
            label,
            command,
            payload,
        } => {
            let line = format!("{label}  [{command} {payload}]");
            draw_list.text(
                (
                    bounds.x + node.style.padding,
                    bounds.y + node.style.padding + node.style.font_size.pixels(),
                ),
                line,
                node.style.foreground,
                node.style.font_size,
            );
            bounds.height
        }
    }
}
