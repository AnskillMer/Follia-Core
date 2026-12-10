#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Open with runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::ui;
    use orbclient::{EventOption, Renderer, Window, K_BKSP, K_DOWN, K_ENTER, K_ESC, K_UP};
    use orbfont::Font;
    use std::{
        path::{Path, PathBuf},
        process::Command,
    };
    let (Ok(font), Some(mut window)) = (
        Font::find(Some("Sans"), None, None),
        Window::new(-1, -1, 564, 414, "Open with"),
    ) else {
        return;
    };
    let accent = ui::current_accent();
    let mut source = std::env::args_os().nth(1).map(PathBuf::from);
    let mut input = source
        .as_ref()
        .and_then(|p| p.to_str())
        .unwrap_or_default()
        .to_owned();
    source = source
        .and_then(|p| p.canonicalize().ok())
        .filter(|p| p.is_file() || p.is_dir());
    let mut edit = source.is_none();
    let mut error = String::new();
    let (mut selected, mut mouse, mut held) = (0, (-1, -1), false);

    fn options(p: &Path) -> Vec<(&'static str, &'static str, &'static str)> {
        if p.is_dir() {
            return vec![("Files", "Browse this folder", "/usr/bin/follia-files")];
        }
        let editor = ("Edit", "Open as UTF-8 text", "/usr/bin/follia-edit");
        let image = (
            "Media Viewer",
            "Open a PNG or JPEG image",
            "/usr/bin/follia-viewer",
        );
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let net = (
            "NetSurf",
            "Open a local HTML document",
            "/usr/bin/netsurf-fb",
        );
        let result = match ext.as_str() {
            "png" | "jpg" | "jpeg" => vec![image, editor],
            "htm" | "html" => vec![net, editor],
            _ => vec![editor],
        };
        result
            .into_iter()
            .filter(|app| Path::new(app.2).is_file())
            .collect()
    }

    loop {
        let apps = source.as_deref().map(options).unwrap_or_default();
        ui::glass_header(
            &mut window,
            &font,
            "↗",
            "Open with",
            "CHOOSE AN APPLICATION   /   COULD OS",
            accent,
        );
        window.rounded_rect(
            18,
            93,
            528,
            45,
            9,
            true,
            if edit { ui::SELECTED } else { ui::SURFACE },
        );
        let label = if input.is_empty() {
            source
                .as_ref()
                .map(|p| p.to_string_lossy())
                .unwrap_or("Enter an absolute or relative path".into())
        } else {
            input.as_str().into()
        };
        ui::label(&mut window, &font, &label, 30, 107, 15.0, ui::INK, 504);
        if !edit {
            for (i, (name, details, _)) in apps.iter().enumerate() {
                let y = 164 + i as i32 * 60;
                window.rounded_rect(
                    18,
                    y,
                    528,
                    52,
                    10,
                    true,
                    if selected == i {
                        ui::SELECTED
                    } else {
                        ui::SURFACE
                    },
                );
                ui::label(&mut window, &font, name, 32, y + 8, 16.0, ui::INK, 490);
                ui::label(
                    &mut window,
                    &font,
                    details,
                    32,
                    y + 30,
                    12.0,
                    ui::MUTED,
                    490,
                );
            }
        }
        ui::label(&mut window, &font, &error, 24, 322, 14.0, ui::MUTED, 510);
        ui::action_button(&mut window, &font, "Cancel", 18, 363, 92, None);
        ui::action_button(
            &mut window,
            &font,
            if edit { "Continue" } else { "Open" },
            425,
            363,
            120,
            Some(accent),
        );
        window.sync();
        for event in window.events() {
            let mut accept = false;
            match event.to_option() {
                EventOption::Quit(_) => return,
                EventOption::Key(e) if e.pressed => match e.scancode {
                    K_ESC => return,
                    K_ENTER => accept = true,
                    K_UP if !edit => selected = selected.saturating_sub(1),
                    K_DOWN if !edit => selected = (selected + 1).min(apps.len().saturating_sub(1)),
                    K_BKSP if edit => {
                        input.pop();
                    }
                    _ => (),
                },
                EventOption::TextInput(e)
                    if edit && !e.character.is_control() && input.len() < 4096 =>
                {
                    input.push(e.character)
                }
                EventOption::Mouse(e) => mouse = (e.x, e.y),
                EventOption::Button(e) => {
                    if e.left && !held {
                        if ui::hit(mouse.0, mouse.1, 18, 93, 528, 45) {
                            edit = true;
                        }
                        if ui::hit(mouse.0, mouse.1, 18, 363, 92, 36) {
                            return;
                        }
                        if ui::hit(mouse.0, mouse.1, 425, 363, 120, 36) {
                            accept = true;
                        }
                        for i in 0..apps.len() {
                            if !edit && ui::hit(mouse.0, mouse.1, 18, 164 + i as i32 * 60, 528, 52)
                            {
                                selected = i;
                            }
                        }
                    }
                    held = e.left;
                }
                _ => (),
            }
            if accept {
                if edit {
                    match (!input.is_empty())
                        .then(|| Path::new(&input).canonicalize())
                        .transpose()
                    {
                        Ok(Some(p)) if p.is_file() || p.is_dir() => {
                            source = Some(p);
                            edit = false;
                            selected = 0;
                            error.clear();
                            break;
                        }
                        _ => error = "Choose an existing file or folder".into(),
                    }
                } else if let (Some((_, _, program)), Some(path)) =
                    (apps.get(selected), source.as_ref())
                {
                    match path
                        .canonicalize()
                        .and_then(|p| Command::new(program).arg(p).spawn())
                    {
                        Ok(_) => return,
                        Err(err) => error = format!("Could not open: {err}"),
                    }
                } else {
                    error = "No matching application is installed".into();
                }
            }
        }
    }
}
