use std::thread;
use std::time::{Duration, Instant};

use crate::render::{Canvas, DrawCommand};
#[cfg(target_os = "vita")]
use font8x8::{BASIC_FONTS, UnicodeFonts};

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

pub fn default_platform() -> Box<dyn Platform> {
    #[cfg(target_os = "vita")]
    {
        Box::new(VitaPlatform::new())
    }

    #[cfg(not(target_os = "vita"))]
    {
        Box::new(HostPlatform::new())
    }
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

#[cfg(target_os = "vita")]
pub struct VitaPlatform {
    framebuffers: [*mut u32; 2],
    framebuffer_uids: [i32; 2],
    frame: SceDisplayFrameBuf,
    display_index: usize,
    draw_index: usize,
    previous_buttons: u32,
}

#[cfg(target_os = "vita")]
impl VitaPlatform {
    const WIDTH: usize = 960;
    const HEIGHT: usize = 544;
    const PITCH: usize = 960;
    const FRAMEBUFFER_SIZE: usize = 2 * 1024 * 1024;

    pub fn new() -> Self {
        unsafe {
            sceCtrlSetSamplingMode(SCE_CTRL_MODE_ANALOG);

            let (framebuffer_uid_0, framebuffer_0) = allocate_framebuffer(c"vitauri-display-0".as_ptr());
            let (framebuffer_uid_1, framebuffer_1) = allocate_framebuffer(c"vitauri-display-1".as_ptr());

            let frame = SceDisplayFrameBuf {
                size: std::mem::size_of::<SceDisplayFrameBuf>(),
                base: framebuffer_0.cast::<std::ffi::c_void>(),
                pitch: Self::PITCH as u32,
                pixelformat: SCE_DISPLAY_PIXELFORMAT_A8B8G8R8,
                width: Self::WIDTH as u32,
                height: Self::HEIGHT as u32,
            };

            let set_result = sceDisplaySetFrameBuf(&frame, SCE_DISPLAY_SETBUF_NEXTFRAME);
            assert!(
                set_result >= 0,
                "failed to set Vita framebuffer: {set_result}"
            );

            let mut platform = Self {
                framebuffers: [framebuffer_0, framebuffer_1],
                framebuffer_uids: [framebuffer_uid_0, framebuffer_uid_1],
                frame,
                display_index: 0,
                draw_index: 1,
                previous_buttons: 0,
            };
            platform.clear_buffer(0, 0xFF141018);
            platform.clear_buffer(1, 0xFF141018);
            platform
        }
    }

    fn clear_buffer(&mut self, index: usize, color: u32) {
        for pixel in self.framebuffer_slice_mut(index).iter_mut() {
            *pixel = color;
        }
    }

    fn framebuffer_slice_mut(&mut self, index: usize) -> &mut [u32] {
        unsafe {
            std::slice::from_raw_parts_mut(
                self.framebuffers[index],
                Self::PITCH * Self::HEIGHT,
            )
        }
    }

    fn draw_rect(&mut self, rect: crate::render::LayoutBox, color: u32) {
        let min_x = rect.x.max(0.0).floor() as usize;
        let min_y = rect.y.max(0.0).floor() as usize;
        let max_x = (rect.x + rect.width).min(Self::WIDTH as f32).ceil() as usize;
        let max_y = (rect.y + rect.height).min(Self::HEIGHT as f32).ceil() as usize;

        if min_x >= max_x || min_y >= max_y {
            return;
        }

        let framebuffer = self.framebuffer_slice_mut(self.draw_index);
        for y in min_y..max_y {
            let row_start = y * Self::PITCH;
            for x in min_x..max_x {
                framebuffer[row_start + x] = color;
            }
        }
    }

    fn draw_text(
        &mut self,
        origin: (f32, f32),
        content: &str,
        color: u32,
        size: crate::render::FontSize,
    ) {
        let scale = match size {
            crate::render::FontSize::Caption => 1_usize,
            crate::render::FontSize::Body => 2_usize,
            crate::render::FontSize::Title => 3_usize,
        };

        let glyph_width = 8 * scale;
        let glyph_height = 8 * scale;
        let advance = glyph_width + scale;
        let mut cursor_x = origin.0.max(0.0).round() as usize;
        let top_y = (origin.1 - glyph_height as f32).max(0.0).round() as usize;

        for ch in content.chars() {
            let bitmap = BASIC_FONTS.get(ch).or_else(|| BASIC_FONTS.get('?'));
            if let Some(bitmap) = bitmap {
                self.draw_glyph(cursor_x, top_y, &bitmap, color, scale);
            }

            cursor_x = cursor_x.saturating_add(advance);
        }
    }

    fn draw_glyph(&mut self, x: usize, y: usize, bitmap: &[u8; 8], color: u32, scale: usize) {
        let framebuffer = self.framebuffer_slice_mut(self.draw_index);

        for (row_index, row_bits) in bitmap.iter().copied().enumerate() {
            for column_index in 0..8_usize {
                if (row_bits >> column_index) & 1 == 0 {
                    continue;
                }

                let pixel_x = x + (column_index * scale);
                let pixel_y = y + (row_index * scale);

                if pixel_x >= Self::WIDTH || pixel_y >= Self::HEIGHT {
                    continue;
                }

                let max_x = (pixel_x + scale).min(Self::WIDTH);
                let max_y = (pixel_y + scale).min(Self::HEIGHT);
                for draw_y in pixel_y..max_y {
                    let row_start = draw_y * Self::PITCH;
                    for draw_x in pixel_x..max_x {
                        framebuffer[row_start + draw_x] = color;
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "vita")]
impl Platform for VitaPlatform {
    fn viewport(&self) -> (f32, f32) {
        (Self::WIDTH as f32, Self::HEIGHT as f32)
    }

    fn next_frame(&mut self) -> InputState {
        unsafe {
            sceDisplayWaitSetFrameBufCB();

            let mut pad = SceCtrlData::default();
            sceCtrlPeekBufferPositive(0, &mut pad, 1);

            let buttons = pad.buttons;
            let pressed = buttons & !self.previous_buttons;
            self.previous_buttons = buttons;

            InputState {
                cross_pressed: (pressed & SCE_CTRL_CROSS) != 0,
                circle_pressed: (pressed & SCE_CTRL_CIRCLE) != 0,
                up_pressed: (pressed & SCE_CTRL_UP) != 0,
                down_pressed: (pressed & SCE_CTRL_DOWN) != 0,
                touch_active: false,
            }
        }
    }

    fn present(&mut self, commands: &[DrawCommand]) {
        for command in commands {
            match command {
                DrawCommand::Clear(color) => self.clear_buffer(self.draw_index, rgba_to_abgr(*color)),
                DrawCommand::FillRect { rect, color } => self.draw_rect(*rect, rgba_to_abgr(*color)),
                DrawCommand::Text {
                    origin,
                    content,
                    color,
                    size,
                } => self.draw_text(*origin, content, rgba_to_abgr(*color), *size),
            }
        }

        unsafe {
            self.frame.base = self.framebuffers[self.draw_index].cast::<std::ffi::c_void>();
            sceDisplaySetFrameBuf(&self.frame, SCE_DISPLAY_SETBUF_NEXTFRAME);
        }

        self.display_index = self.draw_index;
        self.draw_index = (self.display_index + 1) % 2;
    }
}

#[cfg(target_os = "vita")]
impl Drop for VitaPlatform {
    fn drop(&mut self) {
        unsafe {
            let _ = sceDisplaySetFrameBuf(std::ptr::null(), SCE_DISPLAY_SETBUF_IMMEDIATE);
            for uid in self.framebuffer_uids {
                let _ = sceKernelFreeMemBlock(uid);
            }
        }
    }
}

#[cfg(target_os = "vita")]
unsafe fn allocate_framebuffer(name: *const std::ffi::c_char) -> (i32, *mut u32) {
    let framebuffer_uid = unsafe {
        sceKernelAllocMemBlock(
            name,
            SCE_KERNEL_MEMBLOCK_TYPE_USER_CDRAM_RW,
            VitaPlatform::FRAMEBUFFER_SIZE,
            std::ptr::null_mut(),
        )
    };

    assert!(
        framebuffer_uid >= 0,
        "failed to allocate Vita framebuffer: {framebuffer_uid}"
    );

    let mut framebuffer = std::ptr::null_mut();
    let base_result = unsafe { sceKernelGetMemBlockBase(framebuffer_uid, &mut framebuffer) };
    assert!(
        base_result >= 0,
        "failed to map Vita framebuffer: {base_result}"
    );

    (framebuffer_uid, framebuffer.cast::<u32>())
}

#[cfg(target_os = "vita")]
fn rgba_to_abgr(color: crate::render::Color) -> u32 {
    let alpha = (color.a.clamp(0.0, 1.0) * 255.0).round() as u32;
    let red = (color.r.clamp(0.0, 1.0) * 255.0).round() as u32;
    let green = (color.g.clamp(0.0, 1.0) * 255.0).round() as u32;
    let blue = (color.b.clamp(0.0, 1.0) * 255.0).round() as u32;
    (alpha << 24) | (blue << 16) | (green << 8) | red
}

#[cfg(target_os = "vita")]
#[repr(C)]
struct SceDisplayFrameBuf {
    size: usize,
    base: *mut std::ffi::c_void,
    pitch: u32,
    pixelformat: u32,
    width: u32,
    height: u32,
}

#[cfg(target_os = "vita")]
#[derive(Clone, Copy, Default)]
#[repr(C)]
struct SceCtrlData {
    time_stamp: u64,
    buttons: u32,
    lx: u8,
    ly: u8,
    rx: u8,
    ry: u8,
    reserved: [u8; 16],
}

#[cfg(target_os = "vita")]
const SCE_KERNEL_MEMBLOCK_TYPE_USER_CDRAM_RW: u32 = 0x0940_8060;
#[cfg(target_os = "vita")]
const SCE_DISPLAY_PIXELFORMAT_A8B8G8R8: u32 = 0;
#[cfg(target_os = "vita")]
const SCE_DISPLAY_SETBUF_IMMEDIATE: i32 = 0;
#[cfg(target_os = "vita")]
const SCE_DISPLAY_SETBUF_NEXTFRAME: i32 = 1;
#[cfg(target_os = "vita")]
const SCE_CTRL_MODE_ANALOG: i32 = 1;
#[cfg(target_os = "vita")]
const SCE_CTRL_UP: u32 = 0x0000_0010;
#[cfg(target_os = "vita")]
const SCE_CTRL_DOWN: u32 = 0x0000_0040;
#[cfg(target_os = "vita")]
const SCE_CTRL_CIRCLE: u32 = 0x0000_2000;
#[cfg(target_os = "vita")]
const SCE_CTRL_CROSS: u32 = 0x0000_4000;

#[cfg(target_os = "vita")]
#[link(name = "SceCtrl_stub")]
unsafe extern "C" {
    fn sceCtrlSetSamplingMode(mode: i32) -> i32;
    fn sceCtrlPeekBufferPositive(port: i32, pad_data: *mut SceCtrlData, count: i32) -> i32;
}

#[cfg(target_os = "vita")]
#[link(name = "SceDisplay_stub")]
unsafe extern "C" {
    fn sceDisplaySetFrameBuf(frame: *const SceDisplayFrameBuf, sync: i32) -> i32;
    fn sceDisplayWaitSetFrameBufCB() -> i32;
}

#[cfg(target_os = "vita")]
#[link(name = "SceSysmem_stub")]
unsafe extern "C" {
    fn sceKernelAllocMemBlock(
        name: *const std::ffi::c_char,
        mem_type: u32,
        size: usize,
        opt: *mut std::ffi::c_void,
    ) -> i32;
    fn sceKernelGetMemBlockBase(uid: i32, base: *mut *mut std::ffi::c_void) -> i32;
    fn sceKernelFreeMemBlock(uid: i32) -> i32;
}
