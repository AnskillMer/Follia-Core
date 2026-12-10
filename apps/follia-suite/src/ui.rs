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

pub fn current_accent() -> Color {
    use crate::preferences::{read_accent, state_dir, Accent};
    accent_color(
        state_dir()
            .map(|dir| read_accent(&dir))
            .unwrap_or(Accent::Lagoon),
    )
}

pub fn accent_color(accent: crate::preferences::Accent) -> Color {
    use crate::preferences::Accent;
    match accent {
        Accent::Lagoon => Color::rgb(16, 101, 96),
        Accent::Iris => Color::rgb(86, 65, 139),
        Accent::Amber => Color::rgb(139, 79, 35),
    }
}

// Render a softly diffused color layer on the app's surface. Orbital exposes
// transparency, but no backdrop filter for the pixels behind a window.
pub fn glass_header(
    window: &mut Window,
    font: &Font,
    tag: &str,
    title: &str,
    detail: &str,
    accent: Color,
) {
    let w = window.width();
    window.set(BG);
    for y in 0..window.height().min(114) {
        let fade = 114u32.saturating_sub(y);
        let mix = |from: u8, to: u8| ((u32::from(from) * fade + u32::from(to) * y) / 114) as u8;
        window.rect(
            0,
            y as i32,
            w,
            1,
            Color::rgb(mix(216, 243), mix(235, 249), mix(239, 249)),
        );
    }
    if w >= 65 && window.height() >= 75 {
        window.rounded_rect(18, 24, 42, 42, 13, true, accent);
        label(window, font, tag, 29, 35, 17.0, SURFACE, 28);
    }
    label(window, font, title, 74, 18, 25.0, INK, w.saturating_sub(90));
    label(
        window,
        font,
        detail,
        75,
        51,
        13.0,
        MUTED,
        w.saturating_sub(95),
    );
}

pub fn action_button(
    window: &mut Window,
    font: &Font,
    title: &str,
    x: i32,
    y: i32,
    width: u32,
    accent: Option<Color>,
) {
    if width < 20 {
        return;
    }
    window.rounded_rect(x, y, width, 36, 8, true, accent.unwrap_or(SURFACE));
    label(
        window,
        font,
        title,
        x + 11,
        y + 10,
        15.0,
        if accent.is_some() { SURFACE } else { INK },
        width - 18,
    );
}
