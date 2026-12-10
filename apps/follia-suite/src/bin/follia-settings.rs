#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Settings runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::{
        preferences::{read_accent, state_dir, write_accent, Accent},
        ui,
    };
    use orbclient::{EventOption, Renderer, Window, K_ESC};
    use orbfont::Font;
    use std::process::Command;
    let (Ok(font), Some(mut win)) = (
        Font::find(Some("Sans"), None, None),
        Window::new(-1, -1, 696, 482, "Settings"),
    ) else {
        return;
    };
    let dir = state_dir();
    let mut selected = dir.as_deref().map(read_accent).unwrap_or_default();
    let (mut mouse, mut held, mut page) = ((-1, -1), false, 0);
    let mut status = String::new();
    let mut confirm_admin = false;
    loop {
        let accent = ui::accent_color(selected);
        ui::glass_header(
            &mut win,
            &font,
            "S",
            "Settings",
            "PERSONALIZE   /   COULD OS",
            accent,
        );
        win.rounded_rect(18, 92, 168, 360, 14, true, ui::SELECTED);
        for (i, name) in ["Appearance", "System", "Applications"].iter().enumerate() {
            ui::action_button(
                &mut win,
                &font,
                name,
                30,
                110 + i as i32 * 50,
                140,
                (i == page).then_some(accent),
            );
        }
        win.rounded_rect(202, 92, 476, 360, 14, true, ui::SURFACE);
        let title = ["Appearance", "System", "Applications"][page];
        ui::label(&mut win, &font, title, 224, 116, 22.0, ui::INK, 430);
        match page {
            0 => {
                ui::label(
                    &mut win,
                    &font,
                    "Choose an accent for Could apps",
                    224,
                    158,
                    15.0,
                    ui::INK,
                    425,
                );
                ui::label(
                    &mut win,
                    &font,
                    "Open windows get the accent when reopened.",
                    224,
                    181,
                    13.0,
                    ui::MUTED,
                    425,
                );
                for (i, a) in Accent::ALL.into_iter().enumerate() {
                    let x = 224 + 143 * i as i32;
                    win.rounded_rect(x, 225, 130, 60, 9, true, ui::accent_color(a));
                    ui::label(
                        &mut win,
                        &font,
                        a.name(),
                        x + 10,
                        239,
                        16.0,
                        ui::SURFACE,
                        112,
                    );
                    if a == selected {
                        ui::label(
                            &mut win,
                            &font,
                            "Selected",
                            x + 10,
                            261,
                            12.0,
                            ui::SURFACE,
                            112,
                        );
                    }
                }
            }
            1 => {
                let hostname = std::fs::read_to_string("/etc/hostname")
                    .unwrap_or_else(|_| "Not available".into());
                ui::label(
                    &mut win,
                    &font,
                    &format!("Device name  •  {}", hostname.trim()),
                    224,
                    157,
                    16.0,
                    ui::INK,
                    420,
                );
                ui::label(
                    &mut win,
                    &font,
                    "Platform  •  Could OS / Redox",
                    224,
                    191,
                    15.0,
                    ui::MUTED,
                    420,
                );
                ui::label(
                    &mut win,
                    &font,
                    "Interface language is set in the system tray.",
                    224,
                    237,
                    15.0,
                    ui::MUTED,
                    420,
                );
                ui::label(
                    &mut win,
                    &font,
                    "Keyboard layout is set in the Keys tab.",
                    224,
                    267,
                    15.0,
                    ui::MUTED,
                    420,
                );
            }
            _ => {
                ui::label(
                    &mut win,
                    &font,
                    "Open a file with an installed application.",
                    224,
                    158,
                    15.0,
                    ui::MUTED,
                    420,
                );
                ui::action_button(&mut win, &font, "Open with…", 224, 194, 180, Some(accent));
                ui::action_button(&mut win, &font, "Open Terminal", 224, 250, 180, None);
                ui::action_button(
                    &mut win,
                    &font,
                    "Administrator terminal…",
                    224,
                    306,
                    220,
                    None,
                );
            }
        }
        ui::label(&mut win, &font, &status, 224, 413, 14.0, ui::MUTED, 420);
        if confirm_admin {
            win.rounded_rect(76, 98, 544, 300, 16, true, ui::SELECTED);
            win.rounded_rect(87, 109, 522, 278, 12, true, ui::SURFACE);
            ui::label(
                &mut win,
                &font,
                "Open an administrator terminal?",
                111,
                143,
                24.0,
                ui::INK,
                470,
            );
            ui::label(
                &mut win,
                &font,
                "This starts the Redox root shell.",
                111,
                199,
                16.0,
                ui::INK,
                470,
            );
            ui::label(
                &mut win,
                &font,
                "Redox asks for the root password in Terminal.",
                111,
                230,
                15.0,
                ui::MUTED,
                470,
            );
            ui::label(
                &mut win,
                &font,
                "Commands entered there can change the whole system.",
                111,
                258,
                15.0,
                ui::MUTED,
                470,
            );
            ui::action_button(&mut win, &font, "Cancel", 325, 323, 100, None);
            ui::action_button(&mut win, &font, "Continue", 441, 323, 139, Some(accent));
        }
        win.sync();
        for event in win.events() {
            match event.to_option() {
                EventOption::Quit(_) => return,
                EventOption::Key(e) if e.pressed && e.scancode == K_ESC => {
                    if confirm_admin {
                        confirm_admin = false;
                    } else {
                        return;
                    }
                }
                EventOption::Mouse(e) => mouse = (e.x, e.y),
                EventOption::Button(e) => {
                    let click = e.left && !held;
                    held = e.left;
                    if confirm_admin {
                        if click && ui::hit(mouse.0, mouse.1, 325, 323, 100, 36) {
                            confirm_admin = false;
                        } else if click && ui::hit(mouse.0, mouse.1, 441, 323, 139, 36) {
                            confirm_admin = false;
                            status = match Command::new("/usr/bin/follia-terminal")
                                .args(["/usr/bin/su", "root"])
                                .spawn()
                            {
                                Ok(_) => String::new(),
                                Err(err) => err.to_string(),
                            };
                        }
                        continue;
                    }
                    if click {
                        for i in 0..3 {
                            if ui::hit(mouse.0, mouse.1, 30, 110 + i as i32 * 50, 140, 36) {
                                page = i;
                                status.clear();
                            }
                        }
                        if page == 0 {
                            for (i, a) in Accent::ALL.into_iter().enumerate() {
                                if ui::hit(mouse.0, mouse.1, 224 + i as i32 * 143, 225, 130, 60) {
                                    match dir.as_deref().ok().and_then(|p| write_accent(p, a).ok())
                                    {
                                        Some(()) => {
                                            selected = a;
                                            status = format!("Saved {} accent", a.name());
                                        }
                                        None => status = "Could not save your preference".into(),
                                    }
                                }
                            }
                        } else if page == 2 {
                            if ui::hit(mouse.0, mouse.1, 224, 306, 220, 36) {
                                status.clear();
                                confirm_admin = true;
                            }
                            for (y, command) in [
                                (194, "/usr/bin/follia-open"),
                                (250, "/usr/bin/follia-terminal"),
                            ] {
                                if ui::hit(mouse.0, mouse.1, 224, y, 180, 36) {
                                    status = match Command::new(command).spawn() {
                                        Ok(_) => String::new(),
                                        Err(err) => err.to_string(),
                                    };
                                }
                            }
                        }
                    }
                }
                _ => (),
            }
        }
    }
}
