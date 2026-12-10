#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Could Edit runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::{
        ui::{self, INK, MUTED, SELECTED, SURFACE},
        Document,
    };
    use orbclient::{
        EventOption, Renderer, Window, WindowFlag, K_BKSP, K_DEL, K_DOWN, K_ENTER, K_ESC, K_F,
        K_LEFT, K_LEFT_CTRL, K_N, K_O, K_RIGHT, K_RIGHT_CTRL, K_S, K_UP, K_Y, K_Z,
    };
    use orbfont::Font;
    use std::{env, path::PathBuf};

    #[derive(Clone, Copy)]
    enum Action {
        New,
        Open,
        Quit,
    }
    enum Modal {
        Open(String),
        SaveAs(String),
        Find(String),
        Confirm(Action),
    }
    fn perform(action: Action, doc: &mut Document, modal: &mut Option<Modal>, home: &str) -> bool {
        match action {
            Action::New => *doc = Document::new(),
            Action::Open => *modal = Some(Modal::Open(format!("{home}/Documents/"))),
            Action::Quit => return true,
        }
        false
    }
    fn line_cursor(doc: &Document) -> (usize, usize) {
        let before = &doc.text[..doc.cursor];
        let line = before.bytes().filter(|&b| b == b'\n').count();
        let column = before.rsplit('\n').next().unwrap_or("").chars().count();
        (line, column)
    }
    fn move_vertical(doc: &mut Document, delta: isize) {
        let (line, column) = line_cursor(doc);
        let target = (line as isize + delta).max(0) as usize;
        let mut start = 0;
        for (index, part) in doc.text.split('\n').enumerate() {
            if index == target {
                doc.cursor = start
                    + part
                        .char_indices()
                        .nth(column)
                        .map(|(i, _)| i)
                        .unwrap_or(part.len());
                return;
            }
            start += part.len() + 1;
        }
    }
    let home = env::var("HOME").unwrap_or_else(|_| "/home/user".into());
    let mut status = String::from("New document. Ctrl+S to save.");
    let mut doc = match env::args_os().nth(1) {
        Some(path) => match Document::open(&PathBuf::from(path)) {
            Ok(value) => value,
            Err(err) => {
                status = format!("Could not open: {err}");
                Document::new()
            }
        },
        None => Document::new(),
    };
    let font = match Font::find(Some("Sans"), None, None) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Font: {err}");
            return;
        }
    };
    let mut window = match Window::new_flags(-1, -1, 900, 620, "Edit", &[WindowFlag::Resizable]) {
        Some(w) => w,
        None => return,
    };
    let mut modal: Option<Modal> = None;
    let mut scroll = 0usize;
    let mut control = false;
    let mut mouse = (0, 0);
    let mut held = false;
    let mut last_query = String::new();
    let accent = ui::current_accent();
    loop {
        let w = window.width();
        let h = window.height();
        let visible = ((h.saturating_sub(165)) / 24).max(1) as usize;
        let (line, col) = line_cursor(&doc);
        if line < scroll {
            scroll = line;
        }
        if line >= scroll + visible {
            scroll = line + 1 - visible;
        }
        ui::glass_header(
            &mut window,
            &font,
            "E",
            "Edit",
            "TEXT EDITOR   /   COULD OS",
            accent,
        );
        for (label, x, width) in [
            ("New", 20, 66),
            ("Open", 92, 70),
            ("Save", 168, 70),
            ("Save as", 244, 88),
            ("Find", 338, 66),
        ] {
            ui::button(&mut window, &font, label, x, 72, width, label == "Save");
        }
        let name = doc
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".into());
        let title = format!("{}{}", name, if doc.dirty() { "  • unsaved" } else { "" });
        ui::label(
            &mut window,
            &font,
            &title,
            418,
            80,
            14.0,
            MUTED,
            w.saturating_sub(438),
        );
        if w.saturating_sub(40) >= 20 && h.saturating_sub(154) >= 20 {
            window.rounded_rect(20, 116, w - 40, h - 154, 9, true, SURFACE);
        }
        for (row, text) in doc.text.split('\n').skip(scroll).take(visible).enumerate() {
            let y = 127 + row as i32 * 24;
            let shown = text.replace('\t', "    ");
            ui::label(
                &mut window,
                &font,
                &format!("{:>3}", scroll + row + 1),
                30,
                y,
                13.0,
                MUTED,
                38,
            );
            ui::label(
                &mut window,
                &font,
                &shown,
                78,
                y,
                16.0,
                INK,
                w.saturating_sub(108),
            );
            if line == scroll + row && modal.is_none() {
                let prefix: String = text
                    .chars()
                    .take(col)
                    .collect::<String>()
                    .replace('\t', "    ");
                let cursor_x = 78 + font.render(&prefix, 16.0).width() as i32;
                if cursor_x < w as i32 - 28 {
                    window.rect(cursor_x, y, 2, 19, accent);
                }
            }
        }
        ui::label(
            &mut window,
            &font,
            &status,
            24,
            h.saturating_sub(28) as i32,
            13.0,
            MUTED,
            w.saturating_sub(48),
        );
        if let Some(ref prompt) = modal {
            let left = (w.saturating_sub(600) / 2) as i32;
            let top = (h.saturating_sub(172) / 2) as i32;
            window.rounded_rect(left, top, 600, 172, 12, true, SELECTED);
            let (label, value) = match prompt {
                Modal::Open(path) => ("Open UTF-8 text file", path.as_str()),
                Modal::SaveAs(path) => ("Save as a new file", path.as_str()),
                Modal::Find(query) => ("Find text  •  Enter finds next", query.as_str()),
                Modal::Confirm(_) => (
                    "Discard unsaved changes?",
                    "Your edits have not been saved.",
                ),
            };
            ui::label(
                &mut window,
                &font,
                label,
                left + 18,
                top + 16,
                20.0,
                INK,
                560,
            );
            window.rounded_rect(left + 18, top + 52, 564, 42, 7, true, SURFACE);
            ui::label(
                &mut window,
                &font,
                value,
                left + 28,
                top + 63,
                15.0,
                INK,
                544,
            );
            ui::button(
                &mut window,
                &font,
                "Cancel",
                left + 18,
                top + 120,
                90,
                false,
            );
            ui::button(
                &mut window,
                &font,
                if matches!(prompt, Modal::Confirm(_)) {
                    "Discard"
                } else {
                    "Continue"
                },
                left + 475,
                top + 120,
                105,
                true,
            );
        }
        window.sync();
        let mut request: Option<Action> = None;
        let mut save = false;
        let mut save_as = false;
        let mut accept = false;
        let mut cancel = false;
        for event in window.events() {
            match event.to_option() {
                EventOption::Quit(_) => request = Some(Action::Quit),
                EventOption::Resize(_) => (),
                EventOption::Mouse(e) => mouse = (e.x, e.y),
                EventOption::Button(e) => {
                    if e.left && !held {
                        let (x, y) = mouse;
                        if modal.is_some() {
                            let left = (w.saturating_sub(600) / 2) as i32;
                            let top = (h.saturating_sub(172) / 2) as i32;
                            if ui::hit(x, y, left + 18, top + 120, 90, 32) {
                                cancel = true;
                            }
                            if ui::hit(x, y, left + 475, top + 120, 105, 32) {
                                accept = true;
                            }
                        } else {
                            if ui::hit(x, y, 20, 72, 66, 32) {
                                request = Some(Action::New);
                            }
                            if ui::hit(x, y, 92, 72, 70, 32) {
                                request = Some(Action::Open);
                            }
                            if ui::hit(x, y, 168, 72, 70, 32) {
                                save = true;
                            }
                            if ui::hit(x, y, 244, 72, 88, 32) {
                                save_as = true;
                            }
                            if ui::hit(x, y, 338, 72, 66, 32) {
                                modal = Some(Modal::Find(last_query.clone()));
                            }
                            if x >= 78 && y >= 127 && y < 127 + visible as i32 * 24 {
                                let target = scroll + ((y - 127) / 24) as usize;
                                let mut start = 0;
                                for (i, part) in doc.text.split('\n').enumerate() {
                                    if i == target {
                                        doc.cursor = start + part.len();
                                        break;
                                    }
                                    start += part.len() + 1;
                                }
                            }
                        }
                    }
                    held = e.left;
                }
                EventOption::TextInput(e) if !control => {
                    if let Some(
                        Modal::Open(ref mut p) | Modal::SaveAs(ref mut p) | Modal::Find(ref mut p),
                    ) = modal
                    {
                        if !e.character.is_control() {
                            p.push(e.character);
                        }
                    } else if modal.is_none() && !e.character.is_control() {
                        doc.insert(e.character);
                    }
                }
                EventOption::Key(e) => {
                    if e.scancode == K_LEFT_CTRL || e.scancode == K_RIGHT_CTRL {
                        control = e.pressed;
                        continue;
                    }
                    if !e.pressed {
                        continue;
                    }
                    if modal.is_some() {
                        match e.scancode {
                            K_ESC => cancel = true,
                            K_ENTER => accept = true,
                            K_BKSP => {
                                if let Some(
                                    Modal::Open(ref mut p)
                                    | Modal::SaveAs(ref mut p)
                                    | Modal::Find(ref mut p),
                                ) = modal
                                {
                                    p.pop();
                                }
                            }
                            _ => (),
                        }
                    } else if control {
                        match e.scancode {
                            K_S => save = true,
                            K_O => request = Some(Action::Open),
                            K_N => request = Some(Action::New),
                            K_F => modal = Some(Modal::Find(last_query.clone())),
                            K_Z => {
                                if doc.undo() {
                                    status = "Undone".into();
                                }
                            }
                            K_Y => {
                                if doc.redo() {
                                    status = "Redone".into();
                                }
                            }
                            _ => (),
                        }
                    } else {
                        match e.scancode {
                            K_ENTER => doc.insert('\n'),
                            K_BKSP => doc.backspace(),
                            K_DEL => doc.delete(),
                            K_LEFT => doc.left(),
                            K_RIGHT => doc.right(),
                            K_UP => move_vertical(&mut doc, -1),
                            K_DOWN => move_vertical(&mut doc, 1),
                            _ => (),
                        }
                    }
                }
                _ => (),
            }
        }
        if cancel {
            modal = None;
        }
        if accept {
            match modal.take() {
                Some(Modal::Confirm(action)) => {
                    if perform(action, &mut doc, &mut modal, &home) {
                        return;
                    }
                }
                Some(Modal::Open(path)) => match Document::open(&PathBuf::from(&path)) {
                    Ok(value) => {
                        doc = value;
                        status = format!("Opened {path}");
                    }
                    Err(err) => {
                        status = format!("Could not open: {err}");
                        modal = Some(Modal::Open(path));
                    }
                },
                Some(Modal::Find(query)) => {
                    status = if doc.find_next(&query) {
                        "Match found".into()
                    } else {
                        "No matches".into()
                    };
                    last_query = query;
                }
                Some(Modal::SaveAs(path)) => match doc.save(&PathBuf::from(&path)) {
                    Ok(()) => status = format!("Saved {path}"),
                    Err(err) => {
                        status = format!("Could not save: {err}");
                        modal = Some(Modal::SaveAs(path));
                    }
                },
                None => (),
            }
        }
        if let Some(action) = request {
            if doc.dirty() {
                modal = Some(Modal::Confirm(action));
            } else if perform(action, &mut doc, &mut modal, &home) {
                return;
            }
        }
        if save_as || (save && doc.path.is_none()) {
            modal = Some(Modal::SaveAs(format!("{home}/Documents/Untitled.txt")));
        } else if save {
            let path = doc.path.clone().unwrap();
            status = match doc.save(&path) {
                Ok(()) => format!("Saved {}", path.display()),
                Err(err) => format!("Could not save: {err}"),
            };
        }
    }
}
