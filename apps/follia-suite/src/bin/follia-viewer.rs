#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Media Viewer runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::ui;
    use orbclient::{
        image::{Image, ResizeType},
        EventOption, Renderer, Window, WindowFlag, K_ESC, K_O,
    };
    use orbfont::Font;
    use std::{path::PathBuf, process::Command};
    let (Ok(font), Some(mut window)) = (
        Font::find(Some("Sans"), None, None),
        Window::new_flags(-1, -1, 780, 530, "Media Viewer", &[WindowFlag::Resizable]),
    ) else {
        return;
    };
    let accent = ui::current_accent();
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    // Use the image decoder's allocation and dimension limits before handing
    // the validated PNG/JPEG pixels to OrbClient.
    let original = path.as_ref().and_then(|p| {
        let file = std::fs::File::open(p).ok()?;
        let meta = file.metadata().ok()?;
        if !meta.is_file() || meta.len() > 32 * 1024 * 1024 {
            return None;
        }
        let mut reader = image::ImageReader::new(std::io::BufReader::new(file))
            .with_guessed_format()
            .ok()?;
        if !matches!(
            reader.format(),
            Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)
        ) {
            return None;
        }
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(96 * 1024 * 1024);
        reader.limits(limits);
        let rgba = reader.decode().ok()?.into_rgba8();
        Image::from_data(
            rgba.width(),
            rgba.height(),
            rgba.pixels()
                .map(|p| orbclient::Color::rgba(p[0], p[1], p[2], p[3]))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        )
    });
    let (mut mouse, mut held) = ((-1, -1), false);
    let (mut last, mut rendered) = (None, None);
    loop {
        ui::glass_header(
            &mut window,
            &font,
            "M",
            "Media Viewer",
            "IMAGES   /   COULD OS",
            accent,
        );
        let (w, h) = (window.width(), window.height());
        ui::action_button(&mut window, &font, "Open with…", 18, 88, 134, Some(accent));
        if let Some(img) = original.as_ref() {
            if w > 36 && h > 166 {
                let z = (w.saturating_sub(36) as f64 / f64::from(img.width()))
                    .min(h.saturating_sub(166) as f64 / f64::from(img.height()));
                let size = (
                    ((f64::from(img.width()) * z) as u32).max(1),
                    ((f64::from(img.height()) * z) as u32).max(1),
                );
                if last != Some(size) {
                    rendered = Some(img.resize(size.0, size.1, ResizeType::Lanczos3));
                    last = Some(size);
                }
                if let Some(preview) = &rendered {
                    window.image(
                        (w.saturating_sub(size.0) / 2) as i32,
                        132 + (h.saturating_sub(166 + size.1) / 2) as i32,
                        size.0,
                        size.1,
                        preview.data(),
                    );
                }
            }
        } else {
            let text = if path.is_some() {
                "Could not open this image"
            } else {
                "Open a PNG or JPEG image"
            };
            ui::label(
                &mut window,
                &font,
                text,
                34,
                171,
                23.0,
                ui::INK,
                w.saturating_sub(60),
            );
            ui::label(
                &mut window,
                &font,
                "Supported images: up to 4096 × 4096 px, 32 MiB.",
                34,
                210,
                15.0,
                ui::MUTED,
                w.saturating_sub(60),
            );
        }
        window.sync();
        for event in window.events() {
            let mut open = false;
            match event.to_option() {
                EventOption::Quit(_) => return,
                EventOption::Key(e) if e.pressed => match e.scancode {
                    K_ESC => return,
                    K_O => open = true,
                    _ => (),
                },
                EventOption::Mouse(e) => mouse = (e.x, e.y),
                EventOption::Button(e) => {
                    open = e.left && !held && ui::hit(mouse.0, mouse.1, 18, 88, 134, 36);
                    held = e.left;
                }
                _ => (),
            }
            if open {
                let _ = Command::new("/usr/bin/follia-open").spawn();
            }
        }
    }
}
