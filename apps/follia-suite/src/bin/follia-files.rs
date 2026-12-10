#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Could Files runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::{
        ui::{self, ACCENT, INK, MUTED, SELECTED, SURFACE},
        Browser,
    };
    use orbclient::{
        Color, EventOption, Renderer, Window, WindowFlag, K_BKSP, K_DOWN, K_ENTER, K_UP,
    };
    use orbfont::Font;
    use std::{
        env,
        path::PathBuf,
        process::Command,
        time::{Duration, Instant},
    };

    #[derive(Clone, Copy)]
    enum Action {
        Back,
        Forward,
        Up,
        Home,
        Refresh,
        Hidden,
        Open,
        OpenWith,
        Terminal,
        Place(usize),
    }

    const TOOLS: [(&str, Action); 9] = [
        ("Back", Action::Back),
        ("Next", Action::Forward),
        ("Up", Action::Up),
        ("Home", Action::Home),
        ("Refresh", Action::Refresh),
        ("Hidden", Action::Hidden),
        ("Open", Action::Open),
        ("Open with", Action::OpenWith),
        ("Terminal", Action::Terminal),
    ];
    const ROW: i32 = 34;
    const DIVIDER: Color = Color::rgb(217, 231, 229);
    const NAV: Color = Color::rgb(234, 245, 242);

    fn entry_icon(window: &mut Window, x: i32, y: i32, directory: bool) {
        if directory {
            window.rounded_rect(x, y, 10, 8, 2, true, ACCENT);
            window.rounded_rect(x, y + 4, 21, 13, 3, true, Color::rgb(40, 157, 144));
        } else {
            window.rounded_rect(x + 3, y, 15, 19, 3, true, SELECTED);
            for line_y in [y + 6, y + 10] {
                window.rect(x + 7, line_y, 7, 1, ACCENT);
            }
        }
    }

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
            eprintln!("Could Files: {err}");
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
    let mut window = match Window::new_flags(-1, -1, 900, 620, "Files", &[WindowFlag::Resizable]) {
        Some(w) => w,
        None => return,
    };
    let places: Vec<_> = [
        "Home",
        "Desktop",
        "Documents",
        "Downloads",
        "Pictures",
        "Music",
        "Videos",
    ]
    .into_iter()
    .filter_map(|name| {
        let path = if name == "Home" {
            home.clone()
        } else {
            home.join(name)
        };
        let path = path.canonicalize().ok()?;
        path.is_dir().then_some((name, path))
    })
    .collect();
    let accent = ui::current_accent();
    let mut status = String::new();
    let mut scroll = 0usize;
    let mut mouse = (-1, -1);
    let mut held = false;
    let mut last_click: Option<(usize, Instant)> = None;
    loop {
        let w = window.width() as i32;
        let h = window.height() as i32;
        let columns = ((w - 24) / 94).clamp(1, TOOLS.len() as i32);
        let tool_position = |index: usize| {
            (
                12 + (index as i32 % columns) * 94,
                82 + (index as i32 / columns) * 36,
            )
        };
        let path_y = 82 + (TOOLS.len() as i32 + columns - 1) / columns * 36 + 6;
        let body_y = path_y + 42;
        let content_x = if w >= 650 { 186 } else { 12 };
        let list_y = body_y + 29;
        let visible = ((h - 32 - list_y).max(0) / ROW) as usize;
        let visible_places = ((h - 32 - list_y).max(0) / 32) as usize;
        if visible > 0 {
            scroll = scroll
                .min(browser.selected)
                .max((browser.selected + 1).saturating_sub(visible));
        }

        ui::glass_header(
            &mut window,
            &font,
            "F",
            "Files",
            "BROWSE   /   COULD OS",
            accent,
        );
        for (index, &(label, item)) in TOOLS.iter().enumerate() {
            let (x, y) = tool_position(index);
            ui::button(
                &mut window,
                &font,
                label,
                x,
                y,
                88,
                matches!(item, Action::Open)
                    || matches!(item, Action::Hidden) && browser.show_hidden,
            );
        }
        if w >= 55 {
            window.rounded_rect(12, path_y, (w - 24) as u32, 32, 7, true, SURFACE);
            ui::label(
                &mut window,
                &font,
                &browser.current.to_string_lossy(),
                24,
                path_y + 8,
                14.0,
                INK,
                (w - 48) as u32,
            );
        }

        let content_w = w - content_x - 12;
        let body_h = h - 32 - body_y;
        if body_h >= 24 && content_w >= 32 {
            if content_x > 12 {
                window.rounded_rect(12, body_y, 162, body_h as u32, 10, true, NAV);
                ui::label(
                    &mut window,
                    &font,
                    "Places",
                    24,
                    body_y + 7,
                    14.0,
                    MUTED,
                    130,
                );
                for (index, (name, path)) in places.iter().take(visible_places).enumerate() {
                    let y = list_y + index as i32 * 32;
                    if path == &browser.current {
                        window.rounded_rect(18, y, 150, 28, 7, true, SELECTED);
                    }
                    entry_icon(&mut window, 25, y + 6, true);
                    ui::label(&mut window, &font, name, 54, y + 6, 14.0, INK, 107);
                }
            }
            window.rounded_rect(
                content_x,
                body_y,
                content_w as u32,
                body_h as u32,
                10,
                true,
                SURFACE,
            );
            let kind_x = w - 110;
            let details = content_w >= 310;
            let name_width = if details {
                kind_x - content_x - 65
            } else {
                content_w - 60
            };
            ui::label(
                &mut window,
                &font,
                "Name",
                content_x + 14,
                body_y + 7,
                13.0,
                MUTED,
                (content_w - 28) as u32,
            );
            if details {
                ui::label(
                    &mut window,
                    &font,
                    "Type",
                    kind_x,
                    body_y + 7,
                    13.0,
                    MUTED,
                    72,
                );
            }
            window.rect(
                content_x + 10,
                list_y - 3,
                (content_w - 20) as u32,
                1,
                DIVIDER,
            );
            if browser.entries.is_empty() && visible > 0 {
                ui::label(
                    &mut window,
                    &font,
                    "This folder is empty",
                    content_x + 14,
                    list_y + 8,
                    15.0,
                    MUTED,
                    (content_w - 28) as u32,
                );
            }
            for (row, entry) in browser
                .entries
                .iter()
                .skip(scroll)
                .take(visible)
                .enumerate()
            {
                let y = list_y + row as i32 * ROW;
                if scroll + row == browser.selected {
                    window.rounded_rect(
                        content_x + 5,
                        y,
                        (content_w - 10) as u32,
                        30,
                        6,
                        true,
                        SELECTED,
                    );
                }
                entry_icon(&mut window, content_x + 14, y + 6, entry.is_dir);
                ui::label(
                    &mut window,
                    &font,
                    &entry.name.to_string_lossy(),
                    content_x + 48,
                    y + 6,
                    15.0,
                    INK,
                    name_width.max(0) as u32,
                );
                if details {
                    ui::label(
                        &mut window,
                        &font,
                        if entry.is_dir { "Folder" } else { "File" },
                        kind_x,
                        y + 7,
                        13.0,
                        MUTED,
                        72,
                    );
                }
            }
        }
        let summary = if status.is_empty() {
            format!(
                "{} items  •  Hidden {}",
                browser.entries.len(),
                if browser.show_hidden { "shown" } else { "off" }
            )
        } else {
            status.clone()
        };
        if h >= 26 && w >= 32 {
            ui::label(
                &mut window,
                &font,
                &summary,
                14,
                h - 24,
                13.0,
                MUTED,
                (w - 28) as u32,
            );
        }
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
                        for (index, &(_, item)) in TOOLS.iter().enumerate() {
                            let (left, top) = tool_position(index);
                            if ui::hit(x, y, left, top, 88, 32) {
                                action = Some(item);
                            }
                        }
                        if content_x > 12
                            && ui::hit(
                                x,
                                y,
                                18,
                                list_y,
                                150,
                                places.len().min(visible_places) as i32 * 32,
                            )
                        {
                            action = Some(Action::Place(((y - list_y) / 32) as usize));
                        }
                        if content_w >= 32
                            && ui::hit(
                                x,
                                y,
                                content_x + 5,
                                list_y,
                                content_w - 10,
                                visible as i32 * ROW,
                            )
                        {
                            let index = scroll + ((y - list_y) / ROW) as usize;
                            if index < browser.entries.len() {
                                browser.selected = index;
                                if last_click
                                    .map(|(old, at)| {
                                        old == index && at.elapsed() < Duration::from_millis(600)
                                    })
                                    .unwrap_or(false)
                                {
                                    action = Some(Action::Open);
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
                    K_ENTER => action = Some(Action::Open),
                    K_BKSP => action = Some(Action::Up),
                    _ => (),
                },
                _ => (),
            }
        }
        if let Some(action) = action {
            last_click = None;
            let result = match action {
                Action::Back => browser.travel(-1),
                Action::Forward => browser.travel(1),
                Action::Up => {
                    let parent = browser.current.parent().map(|p| p.to_path_buf());
                    if let Some(path) = parent {
                        browser.navigate(&path)
                    } else {
                        Ok(())
                    }
                }
                Action::Home => browser.navigate(&home),
                Action::Refresh => browser.refresh(),
                Action::Hidden => browser.toggle_hidden(),
                Action::Place(index) => browser.navigate(&places[index].1),
                Action::OpenWith => {
                    let path = browser
                        .entries
                        .get(browser.selected)
                        .map(|item| item.path.as_path())
                        .unwrap_or(&browser.current);
                    Command::new("/usr/bin/follia-open")
                        .arg(path)
                        .spawn()
                        .map(|_| ())
                }
                Action::Terminal => Command::new("/usr/bin/follia-terminal")
                    .current_dir(&browser.current)
                    .spawn()
                    .map(|_| ()),
                Action::Open => {
                    let entry = browser.entries.get(browser.selected).cloned();
                    match entry {
                        Some(item) if item.is_dir => browser.navigate(&item.path),
                        Some(item) => {
                            let extension = item
                                .path
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                                .to_ascii_lowercase();
                            let program = if matches!(extension.as_str(), "png" | "jpg" | "jpeg") {
                                "/usr/bin/follia-viewer"
                            } else {
                                "/usr/bin/follia-edit"
                            };
                            Command::new(program).arg(&item.path).spawn().map(|_| ())
                        }
                        None => Ok(()),
                    }
                }
            };
            status = match result {
                Ok(()) => String::new(),
                Err(e) => format!("Could not complete action: {e}"),
            };
        }
    }
}
