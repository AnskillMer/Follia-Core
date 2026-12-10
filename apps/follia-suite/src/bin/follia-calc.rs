#[cfg(not(target_os = "redox"))]
fn main() {
    eprintln!("Calculator runs on Redox.");
}

#[cfg(target_os = "redox")]
fn main() {
    use follia_suite::{calculator::calculate, ui};
    use orbclient::{EventOption, Renderer, Window, K_BKSP, K_ENTER, K_ESC};
    use orbfont::Font;

    let (Ok(font), Some(mut win)) = (
        Font::find(Some("Sans"), None, None),
        Window::new(-1, -1, 416, 546, "Calculator"),
    ) else {
        return;
    };
    let accent = ui::current_accent();
    let (mut value, mut status) = (String::new(), String::new());
    let keys = [
        "AC", "(", ")", "÷", "7", "8", "9", "×", "4", "5", "6", "-", "1", "2", "3", "+", "%", "0",
        ".", "=",
    ];
    let (mut mouse, mut held, mut result_shown) = ((-1, -1), false, false);
    loop {
        ui::glass_header(
            &mut win,
            &font,
            "∑",
            "Calculator",
            "STANDARD   /   COULD OS",
            accent,
        );
        win.rounded_rect(18, 86, 380, 102, 13, true, ui::SURFACE);
        ui::label(
            &mut win,
            &font,
            if value.is_empty() { "0" } else { &value },
            34,
            111,
            30.0,
            ui::INK,
            348,
        );
        ui::label(&mut win, &font, &status, 35, 154, 13.0, ui::MUTED, 348);
        for (i, key) in keys.iter().enumerate() {
            let color = if *key == "=" { Some(accent) } else { None };
            ui::action_button(
                &mut win,
                &font,
                key,
                18 + (i % 4) as i32 * 97,
                210 + (i / 4) as i32 * 61,
                88,
                color,
            );
        }
        ui::label(
            &mut win,
            &font,
            "Type an expression  •  Enter to calculate  •  Esc to clear",
            22,
            518,
            12.0,
            ui::MUTED,
            372,
        );
        win.sync();
        for event in win.events() {
            let mut pressed = None;
            let mut typed = String::new();
            match event.to_option() {
                EventOption::Quit(_) => return,
                EventOption::Mouse(e) => mouse = (e.x, e.y),
                EventOption::Button(e) => {
                    if e.left && !held {
                        pressed = keys
                            .iter()
                            .enumerate()
                            .find(|(i, _)| {
                                ui::hit(
                                    mouse.0,
                                    mouse.1,
                                    18 + (i % 4) as i32 * 97,
                                    210 + (i / 4) as i32 * 61,
                                    88,
                                    36,
                                )
                            })
                            .map(|(_, k)| *k);
                    }
                    held = e.left;
                }
                EventOption::Key(e) if e.pressed => match e.scancode {
                    K_ENTER => pressed = Some("="),
                    K_ESC => pressed = Some("AC"),
                    K_BKSP => {
                        value.pop();
                        status.clear();
                        result_shown = false;
                    }
                    _ => (),
                },
                EventOption::TextInput(e) if "0123456789.+-*/()%= ".contains(e.character) => {
                    typed.push(e.character);
                    pressed = Some(&typed);
                }
                _ => (),
            }
            match pressed {
                Some("AC") => {
                    value.clear();
                    status.clear();
                    result_shown = false;
                }
                Some("=") => {
                    if !value.is_empty() && !result_shown {
                        match calculate(&value) {
                            Ok(result) => {
                                status = format!("{value} =");
                                value = result.to_string();
                                result_shown = true;
                            }
                            Err(err) => status = err.to_owned(),
                        }
                    }
                }
                Some(key) if value.len() < 252 => {
                    if result_shown
                        && key.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '(')
                    {
                        value.clear();
                    }
                    value.push_str(key);
                    result_shown = false;
                    status.clear();
                }
                _ => (),
            }
        }
    }
}
