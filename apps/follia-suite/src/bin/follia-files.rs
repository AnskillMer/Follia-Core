#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Follia Files runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::{
        ui::{self, ACCENT, BG, INK, MUTED, SELECTED, SURFACE},
        Browser,
    };
    use orbclient::{EventOption, Renderer, Window, WindowFlag, K_BKSP, K_DOWN, K_ENTER, K_UP};
    use orbfont::Font;
    use std::{
        env,
        path::PathBuf,
        process::Command,
        time::{Duration, Instant},
    };

    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/home/user"));
    let initial = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| home.clone());
    let mut browser = match Browser::new(&initial).or_else(|_| Browser::new(&home)) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Follia Files: {err}");
            return;
        }
    };
    let font = match Font::find(Some("Sans"), None, None) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Font: {err}");
            return;
        }
    };
    let mut window =
        match Window::new_flags(-1, -1, 900, 620, "Follia Files", &[WindowFlag::Resizable]) {
            Some(w) => w,
            None => return,
        };
    let mut status = String::from("Select a file, then press Enter or Open.");
    let mut scroll = 0usize;
    let mut mouse = (0, 0);
    let mut held = false;
    let mut last_click: Option<(usize, Instant)> = None;
    loop {
        let w = window.width();
        let h = window.height();
        let visible = ((h.saturating_sub(174)) / 36).max(1) as usize;
        if browser.selected < scroll {
            scroll = browser.selected;
        }
        if browser.selected >= scroll + visible {
            scroll = browser.selected + 1 - visible;
        }
        window.set(BG);
        window.rect(0, 0, w, 60, SURFACE);
        ui::label(&mut window, &font, "Follia", 24, 13, 25.0, ACCENT, 100);
        ui::label(&mut window, &font, "Files", 122, 16, 21.0, INK, 160);
        for (label, x, width) in [
            ("Back", 20, 68),
            ("Next", 94, 68),
            ("Up", 168, 55),
            ("Home", 229, 70),
            ("Refresh", 305, 82),
            ("Hidden", 393, 78),
            ("Open", 477, 65),
        ] {
            ui::button(&mut window, &font, label, x, 72, width, label == "Open");
        }
        ui::label(
            &mut window,
            &font,
            &browser.current.to_string_lossy(),
            24,
            117,
            15.0,
            MUTED,
            w.saturating_sub(48),
        );
        let list_w = w.saturating_sub(40);
        if list_w >= 22 && h.saturating_sub(184) >= 22 {
            window.rounded_rect(20, 145, list_w, h.saturating_sub(184), 10, true, SURFACE);
        }
        for (row, entry) in browser
            .entries
            .iter()
            .skip(scroll)
            .take(visible)
            .enumerate()
        {
            let y = 151 + row as i32 * 36;
            if scroll + row == browser.selected && list_w >= 26 {
                window.rounded_rect(26, y, list_w - 12, 32, 6, true, SELECTED);
            }
            let badge = if entry.is_dir { "DIR" } else { "FILE" };
            ui::label(&mut window, &font, badge, 37, y + 7, 12.0, ACCENT, 38);
            ui::label(
                &mut window,
                &font,
                &entry.name.to_string_lossy(),
                85,
                y + 6,
                16.0,
                INK,
                w.saturating_sub(125),
            );
        }
        ui::label(
            &mut window,
            &font,
            &status,
            24,
            h.saturating_sub(30) as i32,
            13.0,
            MUTED,
            w.saturating_sub(48),
        );
        window.sync();
        let mut action = None;
        for event in window.events() {
            match event.to_option() {
                EventOption::Quit(_) => return,
                EventOption::Resize(_) => (),
                EventOption::Mouse(e) => mouse = (e.x, e.y),
                EventOption::Button(e) => {
                    if e.left && !held {
                        let (x, y) = mouse;
                        for (id, left, width) in [
                            (0, 20, 68),
                            (1, 94, 68),
                            (2, 168, 55),
                            (3, 229, 70),
                            (4, 305, 82),
                            (5, 393, 78),
                            (6, 477, 65),
                        ] {
                            if ui::hit(x, y, left, 72, width, 32) {
                                action = Some(id);
                            }
                        }
                        if y >= 151 && y < 151 + visible as i32 * 36 && x >= 20 && x < w as i32 - 20
                        {
                            let index = scroll + ((y - 151) / 36) as usize;
                            if index < browser.entries.len() {
                                browser.selected = index;
                                if last_click
                                    .map(|(old, at)| {
                                        old == index && at.elapsed() < Duration::from_millis(600)
                                    })
                                    .unwrap_or(false)
                                {
                                    action = Some(6);
                                    last_click = None;
                                } else {
                                    last_click = Some((index, Instant::now()));
                                }
                            }
                        }
                    }
                    held = e.left;
                }
                EventOption::Scroll(e) => {
                    if e.y < 0 {
                        browser.selected =
                            (browser.selected + 3).min(browser.entries.len().saturating_sub(1));
                    } else if e.y > 0 {
                        browser.selected = browser.selected.saturating_sub(3);
                    }
                }
                EventOption::Key(e) if e.pressed => match e.scancode {
                    K_UP => browser.selected = browser.selected.saturating_sub(1),
                    K_DOWN => {
                        browser.selected =
                            (browser.selected + 1).min(browser.entries.len().saturating_sub(1))
                    }
                    K_ENTER => action = Some(6),
                    K_BKSP => action = Some(2),
                    _ => (),
                },
                _ => (),
            }
        }
        if let Some(id) = action {
            let result = match id {
                0 => browser.travel(-1),
                1 => browser.travel(1),
                2 => {
                    let parent = browser.current.parent().map(|p| p.to_path_buf());
                    if let Some(path) = parent {
                        browser.navigate(&path)
                    } else {
                        Ok(())
                    }
                }
                3 => browser.navigate(&home),
                4 => browser.refresh(),
                5 => browser.toggle_hidden(),
                6 => {
                    let entry = browser.entries.get(browser.selected).cloned();
                    match entry {
                        Some(item) if item.is_dir => browser.navigate(&item.path),
                        Some(item) => Command::new("follia-edit")
                            .arg(&item.path)
                            .spawn()
                            .map(|_| ()),
                        None => Ok(()),
                    }
                }
                _ => Ok(()),
            };
            status = match result {
                Ok(()) => format!(
                    "{} items  |  Hidden {}",
                    browser.entries.len(),
                    if browser.show_hidden {
                        "shown"
                    } else {
                        "hidden"
                    }
                ),
                Err(e) => format!("Could not complete action: {e}"),
            };
        }
    }
}
