use orbclient::{Color, Renderer, Window};
use orbfont::Font;

pub const BG: Color = Color::rgb(243, 249, 249);
pub const INK: Color = Color::rgb(24, 52, 60);
pub const MUTED: Color = Color::rgb(86, 114, 118);
pub const ACCENT: Color = Color::rgb(17, 134, 135);
pub const SURFACE: Color = Color::rgb(255, 255, 255);
pub const SELECTED: Color = Color::rgb(215, 241, 237);

pub fn label(
    window: &mut Window,
    font: &Font,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    color: Color,
    max_width: u32,
) {
    font.render(text, size)
        .draw_clipped(window, x, y, x, max_width, color);
}

pub fn button(
    window: &mut Window,
    font: &Font,
    title: &str,
    x: i32,
    y: i32,
    width: u32,
    active: bool,
) {
    let color = if active { ACCENT } else { SURFACE };
    window.rounded_rect(x, y, width, 32, 7, true, color);
    label(
        window,
        font,
        title,
        x + 10,
        y + 8,
        15.0,
        if active { SURFACE } else { INK },
        width.saturating_sub(16),
    );
}

pub fn hit(x: i32, y: i32, left: i32, top: i32, width: i32, height: i32) -> bool {
    x >= left && x < left + width && y >= top && y < top + height
}
