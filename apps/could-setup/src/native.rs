use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use anyhow::{ensure, Context, Result};
use orbclient::image::{Image, ResizeType};
use orbclient::rect::Rect;
use orbclient::{Color, EventOption, Renderer, Window, WindowFlag, K_BKSP, K_ENTER, K_ESC, K_TAB};
use orbfont::Font;
use zeroize::Zeroizing;

use crate::flow::{self, Lang, LAYOUTS, MIB};
use crate::system::{self, Disk, InstallEvent};

const PAPER: Color = Color::rgb(251, 251, 245);
const WHITE: Color = Color::rgb(255, 255, 253);
const INK: Color = Color::rgb(22, 54, 49);
const MUTED: Color = Color::rgb(62, 95, 87);
const LIGHT: Color = Color::rgb(226, 239, 226);
const EDGE: Color = Color::rgb(194, 211, 198);
const TEAL: Color = Color::rgb(20, 92, 81);
const DEEP: Color = Color::rgb(25, 65, 63);
const SAND: Color = Color::rgb(248, 231, 208);
const ERROR: Color = Color::rgb(136, 47, 33);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Locale,
    Check,
    Disk,
    Confirm,
    Install,
    Installed,
    Account,
    Privacy,
    Finish,
}
impl Page {
    fn stage(self) -> usize {
        match self {
            Self::Locale | Self::Check => 0,
            Self::Disk | Self::Confirm => 1,
            Self::Install | Self::Installed => 2,
            Self::Account => 3,
            Self::Privacy => 4,
            Self::Finish => 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Next,
    Back,
    Try,
    Locale(Lang),
    Layout,
    Scan,
    MoreDisks,
    Disk(usize),
    Erase,
    Field(usize),
    Restart,
}
#[derive(Clone, Copy)]
struct Area(i32, i32, u32, u32);
impl Area {
    fn hit(self, (x, y): (i32, i32)) -> bool {
        x >= self.0 && x < self.0 + self.2 as i32 && y >= self.1 && y < self.1 + self.3 as i32
    }
}
struct Painter<'a> {
    window: &'a mut Window,
    font: &'a Font,
    scale: f32,
    offset: (i32, i32),
    controls: Vec<(Action, Area)>,
    focus: Option<Action>,
    hover: Option<Action>,
}
impl Painter<'_> {
    fn scale(&self, n: i32) -> i32 {
        (n as f32 * self.scale).round() as i32
    }
    fn at(&self, a: Area) -> Area {
        Area(
            self.offset.0 + self.scale(a.0),
            self.offset.1 + self.scale(a.1),
            self.scale(a.2 as i32).max(1) as u32,
            self.scale(a.3 as i32).max(1) as u32,
        )
    }
    fn round(&mut self, area: Area, r: i32, color: Color) {
        let Area(x, y, w, h) = self.at(area);
        let r = (self.scale(r).max(0) as u32).min(w.min(h).saturating_sub(3) / 2);
        if r == 0 {
            self.window.rect(x, y, w, h, color);
        } else {
            self.window.rounded_rect(x, y, w, h, r, true, color);
        }
    }
    fn text(&mut self, s: &str, area: Area, size: f32, color: Color) {
        let Area(x, y, w, h) = self.at(area);
        let size = size * self.scale;
        let mut t = self.font.render(s, size);
        if t.width() > w {
            let mut short: String = s.chars().take(160).collect();
            while !short.is_empty() {
                short.pop();
                t = self.font.render(&format!("{short}…"), size);
                if t.width() <= w {
                    break;
                }
            }
        }
        t.draw(
            self.window,
            x,
            y + (h as i32 - t.height() as i32) / 2,
            color,
        );
    }
    fn button(&mut self, a: Action, area: Area, label: &str, primary: bool, enabled: bool) {
        let hot = self.hover == Some(a) && enabled;
        if self.focus == Some(a) && enabled {
            self.round(
                Area(area.0 - 2, area.1 - 2, area.2 + 4, area.3 + 4),
                12,
                TEAL,
            );
        }
        self.round(
            area,
            10,
            match (primary, enabled, hot) {
                (_, false, _) => LIGHT,
                (true, true, false) => TEAL,
                (true, true, true) => DEEP,
                (false, true, true) => LIGHT,
                _ => WHITE,
            },
        );
        self.text(
            label,
            Area(area.0 + 12, area.1, area.2 - 21, area.3),
            16.5,
            if primary && enabled {
                WHITE
            } else if enabled {
                INK
            } else {
                MUTED
            },
        );
        if enabled {
            self.controls.push((a, self.at(area)));
        }
    }
    fn field(&mut self, n: usize, a: Area, label: &str, value: &str, secret: bool) {
        let id = Action::Field(n);
        self.text(label, Area(a.0, a.1 - 22, a.2, 21), 15.0, MUTED);
        self.round(a, 10, if self.focus == Some(id) { TEAL } else { EDGE });
        self.round(Area(a.0 + 2, a.1 + 2, a.2 - 4, a.3 - 4), 8, WHITE);
        let shown = if secret {
            "•".repeat(value.chars().count().min(28))
        } else {
            value.to_owned()
        };
        let cursor = if self.focus == Some(id) { "|" } else { "" };
        self.text(
            &format!("{shown}{cursor}"),
            Area(a.0 + 12, a.1, a.2 - 24, a.3),
            18.0,
            INK,
        );
        self.controls.push((id, self.at(a)));
    }
}

struct Wizard {
    page: Page,
    live: bool,
    lang: Lang,
    layout: usize,
    ram: Option<u64>,
    source_mib: u64,
    disks: Vec<Disk>,
    selected: Option<usize>,
    disk_page: usize,
    erase: bool,
    fields: [Zeroizing<String>; 4],
    status: String,
    failed: bool,
    progress: u8,
    worker: Option<Receiver<InstallEvent>>,
}
impl Wizard {
    fn t<'a>(&self, en: &'a str, ru: &'a str) -> &'a str {
        self.lang.pick(en, ru)
    }
    fn new(live: bool, source_mib: u64) -> Self {
        let lang =
            if !live && std::fs::read_to_string(system::PENDING).is_ok_and(|s| s.trim() == "ru") {
                Lang::Ru
            } else {
                Lang::En
            };
        let layout = std::fs::read_to_string(system::KEYMAP)
            .ok()
            .and_then(|key| LAYOUTS.iter().position(|l| l.0 == key.trim()))
            .unwrap_or(0);
        let mut wizard = Self {
            page: if live { Page::Locale } else { Page::Account },
            live,
            lang,
            layout,
            ram: system::memory_mib(),
            source_mib,
            disks: Vec::new(),
            selected: None,
            disk_page: 0,
            erase: false,
            fields: [
                Zeroizing::new(String::new()),
                Zeroizing::new("could-pc".into()),
                Zeroizing::new(String::new()),
                Zeroizing::new(String::new()),
            ],
            status: String::new(),
            failed: false,
            progress: 0,
            worker: None,
        };
        if !live {
            if let Err(err) = system::apply_layout(layout) {
                wizard.error(err);
            }
        }
        wizard
    }
    fn eligible(&self, d: &Disk) -> bool {
        d.blank && d.bytes / MIB >= flow::required_disk_mib(self.source_mib)
    }
    fn selected(&self) -> Option<&Disk> {
        let disk = self.disks.get(self.selected?)?;
        self.eligible(disk).then_some(disk)
    }
    fn error(&mut self, err: impl std::fmt::Display) {
        self.status = format!("{err}");
        self.failed = true;
    }
    fn rescan(&mut self) {
        self.selected = None;
        self.disk_page = 0;
        self.erase = false;
        match system::scan() {
            Ok(disks) => self.disks = disks,
            Err(err) => {
                self.disks.clear();
                self.error(err);
            }
        }
    }
    fn poll(&mut self) -> bool {
        let Some(events) = &self.worker else {
            return false;
        };
        let mut changed = false;
        loop {
            changed |= match events.try_recv() {
                Ok(InstallEvent::Boot) => {
                    self.status = self
                        .t(
                            "Creating the UEFI and RedoxFS partitions…",
                            "Создаём разделы EFI и RedoxFS…",
                        )
                        .into();
                    true
                }
                Ok(InstallEvent::Copy(pct)) => {
                    self.progress = pct;
                    self.status = self
                        .t(
                            "Copying the live system…",
                            "Переносим систему из Live-образа…",
                        )
                        .into();
                    true
                }
                Ok(InstallEvent::Finish) => {
                    self.progress = 100;
                    self.status = self
                        .t("Finalizing the first boot…", "Готовим первый запуск…")
                        .into();
                    true
                }
                Ok(InstallEvent::Done(res)) => {
                    self.worker = None;
                    match res {
                        Ok(()) => {
                            self.page = Page::Installed;
                            self.status.clear();
                        }
                        Err(err) => self.error(format_args!("{err:#}")),
                    }
                    return true;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.error(self.t(
                        "Install worker stopped unexpectedly.",
                        "Процесс установки неожиданно завершился.",
                    ));
                    return true;
                }
                Err(mpsc::TryRecvError::Empty) => return changed,
            };
        }
    }
    fn back(&mut self) {
        self.page = match self.page {
            Page::Check => Page::Locale,
            Page::Disk => Page::Check,
            Page::Confirm => Page::Disk,
            Page::Privacy => Page::Account,
            Page::Install if self.worker.is_none() => {
                self.rescan();
                Page::Disk
            }
            other => other,
        };
        self.erase = false;
    }
    fn action(&mut self, action: Action) -> bool {
        if self.worker.is_some() {
            return false;
        }
        self.failed = false;
        self.status.clear();
        match action {
            Action::Try if self.live => {
                if let Err(err) =
                    std::fs::write(system::KEYMAP, format!("{}\n", LAYOUTS[self.layout].0))
                {
                    self.error(err);
                } else {
                    return true;
                }
            }
            Action::Back => self.back(),
            Action::Locale(lang) => self.lang = lang,
            Action::Layout => {
                let next = (self.layout + 1) % LAYOUTS.len();
                match system::apply_layout(next) {
                    Ok(()) => self.layout = next,
                    Err(err) => self.error(err),
                }
            }
            Action::Scan => self.rescan(),
            Action::MoreDisks => {
                self.disk_page = (self.disk_page + 1) % self.disks.len().div_ceil(4).max(1);
                self.selected = None;
                self.erase = false;
            }
            Action::Disk(i) => {
                if self.disks.get(i).is_some_and(|d| self.eligible(d)) {
                    self.selected = Some(i);
                    self.erase = false;
                }
            }
            Action::Erase => self.erase = !self.erase,
            Action::Restart if self.page == Page::Installed => {
                match Command::new("/usr/bin/shutdown").arg("-r").spawn() {
                    Ok(_) => self.status = self.t("Restarting…", "Перезагрузка…").into(),
                    Err(err) => self.error(err),
                }
            }
            Action::Next => {
                match self.page {
                    Page::Locale => self.page = Page::Check,
                    Page::Check if self.ram.is_none_or(|r| r >= flow::MIN_RAM_MIB) => {
                        self.rescan();
                        self.page = Page::Disk;
                    }
                    Page::Disk if self.selected().is_some() => self.page = Page::Confirm,
                    Page::Confirm if self.erase => {
                        if let Some(disk) = self.selected().cloned() {
                            let (tx, rx) = mpsc::channel();
                            let (lang, layout) = (self.lang, self.layout);
                            self.worker = Some(rx);
                            self.page = Page::Install;
                            self.progress = 0;
                            self.status = self
                                .t(
                                    "Validating the source and selected disk…",
                                    "Проверяем образ и выбранный накопитель…",
                                )
                                .into();
                            std::thread::spawn(move || {
                                let result = system::install(&disk, lang, layout, |v| {
                                    let _ = tx.send(v);
                                });
                                let _ = tx.send(InstallEvent::Done(result));
                            });
                        }
                    }
                    Page::Account => {
                        let [user, host, pass, confirm] = &self.fields;
                        if !flow::valid_user(user) {
                            self.error(self.t("Use 2–24 lowercase Latin letters, digits or hyphens for the account.", "Имя: 2–24 строчных латинских символа, цифры или дефис."));
                        } else if !flow::valid_host(host) {
                            self.error(self.t(
                                "Enter a valid computer name.",
                                "Введите корректное имя компьютера.",
                            ));
                        } else if !flow::valid_password(pass, confirm) {
                            self.error(self.t(
                                "Passwords must match and contain at least 8 characters.",
                                "Пароли должны совпадать и содержать минимум 8 символов.",
                            ));
                        } else {
                            self.page = Page::Privacy;
                        }
                    }
                    Page::Privacy => {
                        let [name, host, password, _] = &self.fields;
                        match system::first_boot(self.lang, self.layout, name, host, password) {
                            Ok(()) => {
                                self.fields[2] = Zeroizing::new(String::new());
                                self.fields[3] = Zeroizing::new(String::new());
                                self.page = Page::Finish;
                            }
                            Err(err) => self.error(format_args!("{err:#}")),
                        }
                    }
                    Page::Finish => return true,
                    _ => (),
                }
            }
            _ => (),
        }
        false
    }
    fn title(&self) -> &str {
        match self.page {
            Page::Locale => self.t("Make yourself at home", "Добро пожаловать"),
            Page::Check => self.t("Check this computer", "Проверка компьютера"),
            Page::Disk => self.t("Choose a destination", "Выберите накопитель"),
            Page::Confirm => self.t("Review before installing", "Проверьте перед установкой"),
            Page::Install => self.t("Installing Could OS", "Установка Could OS"),
            Page::Installed => self.t("Ready for the first boot", "Готово к первому запуску"),
            Page::Account => self.t("Set up your account", "Создайте учётную запись"),
            Page::Privacy => self.t("Network and privacy", "Сеть и приватность"),
            Page::Finish => self.t("Your workspace is ready", "Рабочий стол готов"),
        }
    }
    fn draw(&self, p: &mut Painter<'_>) {
        p.round(Area(49, 45, 1022, 625), 27, Color::rgba(11, 44, 42, 70));
        p.round(Area(49, 37, 1022, 625), 27, PAPER);
        p.round(Area(49, 37, 313, 625), 26, DEEP);
        p.round(Area(331, 37, 31, 625), 0, DEEP);
        p.round(Area(77, 67, 38, 38), 13, LIGHT);
        p.text("C", Area(88, 68, 23, 38), 26.0, DEEP);
        p.text("Could OS", Area(127, 66, 205, 42), 26.0, WHITE);
        p.text(
            self.t("SETUP ASSISTANT", "МАСТЕР УСТАНОВКИ"),
            Area(78, 122, 260, 26),
            14.0,
            Color::rgb(175, 212, 199),
        );
        let phases = [
            self.t("Live environment", "Live-среда"),
            self.t("Storage", "Накопитель"),
            self.t("Install the system", "Установка системы"),
            self.t("First boot", "Первый запуск"),
            self.t("Profile and privacy", "Профиль и приватность"),
            self.t("Get started", "Начало работы"),
        ];
        for (i, label) in phases.iter().enumerate() {
            let y = 174 + 59 * i as i32;
            let active = i == self.page.stage();
            if active {
                p.round(Area(72, y, 264, 46), 12, Color::rgb(53, 108, 96));
            }
            p.round(
                Area(81, y + 10, 27, 26),
                10,
                if active {
                    LIGHT
                } else {
                    Color::rgb(46, 85, 79)
                },
            );
            p.text(
                &format!("{}", i + 1),
                Area(90, y + 10, 20, 27),
                15.0,
                if active { DEEP } else { WHITE },
            );
            p.text(label, Area(120, y, 208, 46), 17.0, WHITE);
        }
        p.text(
            self.t(
                "LOCAL SETUP   /   X86_64",
                "ЛОКАЛЬНАЯ УСТАНОВКА   /   X86_64",
            ),
            Area(79, 601, 255, 30),
            13.0,
            Color::rgb(175, 212, 199),
        );
        p.text(
            self.t(
                "COULD SYSTEMS  /  GUIDED SETUP",
                "COULD OS  /  ПОШАГОВАЯ УСТАНОВКА",
            ),
            Area(401, 69, 620, 25),
            13.5,
            TEAL,
        );
        p.text(self.title(), Area(401, 105, 620, 58), 41.0, INK);
        self.content(p);
        if !self.status.is_empty() {
            p.round(
                Area(401, 547, 627, 36),
                8,
                if self.failed { SAND } else { LIGHT },
            );
            p.text(
                &self.status,
                Area(414, 547, 606, 36),
                14.5,
                if self.failed { ERROR } else { INK },
            );
        }
        p.round(Area(397, 594, 634, 1), 0, EDGE);
        if self.live
            && matches!(
                self.page,
                Page::Locale | Page::Check | Page::Disk | Page::Confirm
            )
        {
            p.button(
                Action::Try,
                Area(401, 609, 172, 35),
                self.t("Try Could OS", "Пробный запуск"),
                false,
                true,
            );
        }
        let back = matches!(
            self.page,
            Page::Check | Page::Disk | Page::Confirm | Page::Privacy
        ) || (self.page == Page::Install && self.worker.is_none());
        if back {
            p.button(
                Action::Back,
                Area(743, 607, 100, 38),
                self.t("Back", "Назад"),
                false,
                true,
            );
        }
        match self.page {
            Page::Install => (),
            Page::Installed => p.button(
                Action::Restart,
                Area(848, 607, 180, 38),
                self.t("Restart", "Перезагрузить"),
                true,
                true,
            ),
            page => {
                let enabled = match page {
                    Page::Check => self.ram.is_none_or(|r| r >= flow::MIN_RAM_MIB),
                    Page::Disk => self.selected().is_some(),
                    Page::Confirm => self.erase && self.selected().is_some(),
                    _ => true,
                };
                let label = match page {
                    Page::Confirm => self.t("Erase and install", "Стереть и установить"),
                    Page::Privacy => self.t("Save profile", "Сохранить профиль"),
                    Page::Finish => self.t("Open sign-in", "Перейти ко входу"),
                    _ => self.t("Continue", "Продолжить"),
                };
                p.button(Action::Next, Area(848, 607, 180, 38), label, true, enabled);
            }
        }
    }
    fn line(&self, p: &mut Painter<'_>, y: i32, label: &str, sub: &str) {
        p.round(Area(401, y, 627, 64), 11, WHITE);
        p.text(label, Area(416, y + 4, 593, 28), 19.0, INK);
        p.text(sub, Area(416, y + 31, 593, 28), 15.0, MUTED);
    }
    fn content(&self, p: &mut Painter<'_>) {
        let subtitle =
            |p: &mut Painter<'_>, s: &str| p.text(s, Area(401, 169, 625, 38), 17.0, MUTED);
        match self.page {
            Page::Locale => {
                subtitle(
                    p,
                    self.t(
                        "Try the desktop or prepare this computer for installation.",
                        "Запустите рабочий стол или подготовьте компьютер к установке.",
                    ),
                );
                p.text(
                    self.t("Setup language", "Язык мастера"),
                    Area(401, 223, 600, 25),
                    16.0,
                    INK,
                );
                p.button(
                    Action::Locale(Lang::En),
                    Area(401, 255, 208, 48),
                    "English",
                    self.lang == Lang::En,
                    true,
                );
                p.button(
                    Action::Locale(Lang::Ru),
                    Area(619, 255, 208, 48),
                    "Русский",
                    self.lang == Lang::Ru,
                    true,
                );
                p.text(
                    self.t("Keyboard layout", "Раскладка клавиатуры"),
                    Area(401, 327, 600, 25),
                    16.0,
                    INK,
                );
                p.button(
                    Action::Layout,
                    Area(401, 358, 336, 48),
                    &format!(
                        "{}  ·  {}",
                        LAYOUTS[self.layout].1,
                        self.t("Change", "Сменить")
                    ),
                    false,
                    true,
                );
                self.line(
                    p,
                    439,
                    self.t("Time zone  ·  UTC", "Часовой пояс  ·  UTC"),
                    self.t(
                        "This build uses UTC. The selected layout is kept after installation.",
                        "Эта сборка использует UTC. Раскладка сохранится после установки.",
                    ),
                );
            }
            Page::Check => {
                subtitle(
                    p,
                    self.t(
                        "Setup checks the live image and the resources it can read.",
                        "Мастер проверяет образ и доступные сведения о компьютере.",
                    ),
                );
                let value = self.ram.map_or_else(
                    || {
                        self.t("Not reported by the driver", "Драйвер не сообщил объём")
                            .into()
                    },
                    |m| format!("{m} MiB"),
                );
                self.line(
                    p,
                    221,
                    &format!("{}  ·  {value}", self.t("Memory", "Оперативная память")),
                    &format!(
                        "{} {} MiB",
                        self.t("Minimum for setup:", "Минимум для мастера:"),
                        flow::MIN_RAM_MIB
                    ),
                );
                let cpu = std::thread::available_parallelism().map_or(1, |n| n.get());
                self.line(
                    p,
                    298,
                    &format!(
                        "x86_64  ·  {cpu} {}",
                        self.t("logical CPUs", "логических ЦП")
                    ),
                    self.t(
                        "CPU frequency is not used as a pass/fail requirement.",
                        "Частота процессора не используется как критерий допуска.",
                    ),
                );
                self.line(
                    p,
                    375,
                    &format!(
                        "{}  ·  {} MiB",
                        self.t("Live image", "Live-образ"),
                        self.source_mib
                    ),
                    &format!(
                        "{} {} MiB",
                        self.t(
                            "Minimum destination capacity:",
                            "Минимальная ёмкость накопителя:"
                        ),
                        flow::required_disk_mib(self.source_mib)
                    ),
                );
            }
            Page::Disk => {
                subtitle(
                    p,
                    self.t(
                        "Select an internal disk with empty partition metadata.",
                        "Выберите внутренний накопитель без обнаруженной разметки.",
                    ),
                );
                if self.disks.is_empty() {
                    self.line(
                        p,
                        221,
                        self.t("No eligible disk found", "Подходящий накопитель не найден"),
                        self.t(
                            "Connect an empty NVMe or SATA disk, then scan again.",
                            "Подключите пустой NVMe или SATA-диск и запустите новый поиск.",
                        ),
                    );
                }
                for (row, (i, d)) in self
                    .disks
                    .iter()
                    .enumerate()
                    .skip(self.disk_page * 4)
                    .take(4)
                    .enumerate()
                {
                    let state = if d.sector_bytes != 512 {
                        self.t("Requires 512-byte sectors", "Требуются секторы по 512 байт")
                    } else if self.eligible(d) {
                        self.t("Empty metadata", "Разметка не обнаружена")
                    } else {
                        self.t(
                            "Existing metadata or too small",
                            "Есть разметка или мало места",
                        )
                    };
                    p.button(
                        Action::Disk(i),
                        Area(401, 219 + row as i32 * 52, 627, 45),
                        &format!("{}  ·  {} MiB  ·  {state}", d.short(), d.bytes / MIB),
                        self.selected == Some(i),
                        self.eligible(d),
                    );
                }
                p.button(
                    Action::Scan,
                    Area(401, 438, 208, 38),
                    self.t("Scan again", "Повторить поиск"),
                    false,
                    true,
                );
                let pages = self.disks.len().div_ceil(4);
                if pages > 1 {
                    p.button(
                        Action::MoreDisks,
                        Area(623, 438, 248, 38),
                        &format!(
                            "{}  {}/{}",
                            self.t("More disks", "Другие диски"),
                            self.disk_page + 1,
                            pages
                        ),
                        false,
                        true,
                    );
                }
                p.text(
                    self.t(
                        "Clean install only. Dual-boot and manual partitioning are unavailable.",
                        "Только чистая установка. Dual-boot и ручная разметка недоступны.",
                    ),
                    Area(401, 492, 627, 40),
                    15.0,
                    MUTED,
                );
            }
            Page::Confirm => {
                subtitle(
                    p,
                    self.t(
                        "Double-check the destination. This cannot be undone.",
                        "Ещё раз проверьте накопитель. Операцию нельзя отменить.",
                    ),
                );
                if let Some(d) = self.selected() {
                    self.line(
                        p,
                        219,
                        &format!("{}  ·  {} MiB", d.short(), d.bytes / MIB),
                        self.t(
                            "GPT → EFI (64 MiB) → RedoxFS. No swap partition.",
                            "GPT → EFI (64 МиБ) → RedoxFS. Без раздела подкачки.",
                        ),
                    );
                }
                p.round(Area(401, 306, 627, 80), 11, SAND);
                p.text(
                    self.t(
                        "Everything on this disk will be erased",
                        "Все данные на выбранном диске будут удалены",
                    ),
                    Area(416, 314, 598, 29),
                    20.0,
                    ERROR,
                );
                p.text(
                    self.t(
                        "Back up anything you want to keep before continuing.",
                        "Перед продолжением сохраните нужные данные на другом носителе.",
                    ),
                    Area(416, 343, 598, 28),
                    16.0,
                    ERROR,
                );
                let mark = if self.erase { "[✓]" } else { "[ ]" };
                p.button(
                    Action::Erase,
                    Area(401, 413, 591, 48),
                    &format!(
                        "{mark} {}",
                        self.t(
                            "I confirm the selected disk can be erased",
                            "Подтверждаю полное стирание выбранного диска"
                        )
                    ),
                    self.erase,
                    true,
                );
            }
            Page::Install => {
                subtitle(
                    p,
                    self.t(
                        "Could OS is preparing the disk and transferring the live image.",
                        "Мастер размечает накопитель и переносит Live-образ.",
                    ),
                );
                p.round(Area(401, 253, 627, 24), 11, LIGHT);
                if self.progress > 0 {
                    p.round(
                        Area(401, 253, 627 * u32::from(self.progress) / 100, 24),
                        11,
                        TEAL,
                    );
                }
                p.text(
                    &format!("{}%", self.progress),
                    Area(401, 298, 260, 58),
                    46.0,
                    INK,
                );
                if self.failed {
                    self.line(
                        p,
                        382,
                        self.t("Installation did not finish", "Установка не завершена"),
                        self.t(
                            "The target may be partially written. No automatic retry.",
                            "Диск мог быть изменён. Автоматического повтора не будет.",
                        ),
                    );
                } else {
                    self.line(
                        p,
                        382,
                        self.t("Keep the computer powered on", "Не выключайте компьютер"),
                        self.t(
                            "Do not disconnect either storage device while copying.",
                            "Не отключайте носитель и накопитель во время записи.",
                        ),
                    );
                }
            }
            Page::Installed => {
                subtitle(
                    p,
                    self.t(
                        "The system was copied to the selected disk.",
                        "Система перенесена на выбранный накопитель.",
                    ),
                );
                self.line(
                    p,
                    228,
                    self.t("1  Remove the live media", "1  Извлеките Live-носитель"),
                    self.t(
                        "In a VM, disconnect the ISO or select the installed disk at boot.",
                        "В виртуальной машине отключите ISO или выберите диск при загрузке.",
                    ),
                );
                self.line(
                    p,
                    305,
                    self.t("2  Restart into Could OS", "2  Перезагрузитесь в Could OS"),
                    self.t(
                        "Your account and workspace will be created on first boot.",
                        "Учётная запись и папки будут созданы при первом запуске.",
                    ),
                );
            }
            Page::Account => {
                subtitle(
                    p,
                    self.t(
                        "Create a local profile; this also sets the administrator password.",
                        "Создайте локальный профиль. Этот пароль получит и администратор.",
                    ),
                );
                let labels = [
                    self.t("Account name", "Имя пользователя"),
                    self.t("Computer name", "Имя компьютера"),
                    self.t(
                        "Password (at least 8 characters)",
                        "Пароль (минимум 8 символов)",
                    ),
                    self.t("Confirm password", "Повторите пароль"),
                ];
                for i in 0..4 {
                    let x = if i % 2 == 0 { 401 } else { 720 };
                    let y = 265 + 105 * (i / 2) as i32;
                    p.field(i, Area(x, y, 307, 50), labels[i], &self.fields[i], i >= 2);
                }
                p.button(
                    Action::Layout,
                    Area(401, 475, 336, 42),
                    &format!(
                        "{}  ·  {}",
                        LAYOUTS[self.layout].1,
                        self.t("Change", "Сменить")
                    ),
                    false,
                    true,
                );
            }
            Page::Privacy => {
                subtitle(
                    p,
                    self.t(
                        "Your profile can be created without an internet connection.",
                        "Для создания профиля интернет не требуется.",
                    ),
                );
                self.line(
                    p,
                    220,
                    self.t("Local profile", "Локальный профиль"),
                    self.t(
                        "Documents, Downloads and Desktop will be created for your account.",
                        "Мастер создаст папки «Документы», «Загрузки» и «Рабочий стол».",
                    ),
                );
                self.line(
                    p,
                    298,
                    self.t("No setup telemetry", "Без телеметрии мастера"),
                    self.t(
                        "This assistant does not send profile or device data.",
                        "Мастер не отправляет данные профиля или устройства.",
                    ),
                );
                self.line(
                    p,
                    376,
                    self.t("Network can wait", "Сеть можно настроить позже"),
                    self.t(
                        "Connection and driver support depend on the hardware.",
                        "Подключение и работа драйверов зависят от оборудования.",
                    ),
                );
            }
            Page::Finish => {
                subtitle(
                    p,
                    self.t(
                        "Sign in with the account and password you just created.",
                        "Войдите с только что созданным именем пользователя и паролем.",
                    ),
                );
                self.line(
                    p,
                    226,
                    self.t("Start with Could Files", "Начните с Could Files"),
                    self.t(
                        "Find your personal folders in the app menu.",
                        "Личные папки доступны из меню приложений.",
                    ),
                );
                self.line(
                    p,
                    304,
                    self.t(
                        "Check for a Could OS release",
                        "Проверьте наличие свежей версии",
                    ),
                    self.t(
                        "Open Updates in the system tray once the network is available.",
                        "Когда сеть станет доступна, откройте Updates в системном трее.",
                    ),
                );
                self.line(
                    p,
                    382,
                    self.t("Review devices", "Проверьте устройства"),
                    self.t(
                        "Driver installation and system updates still require manual setup.",
                        "Установка драйверов и обновлений выполняется вручную.",
                    ),
                );
            }
        }
    }
}

pub fn run() -> Result<()> {
    ensure!(
        system::is_root(),
        "Could Setup requires the trusted greeter session"
    );
    let source = system::live_mib();
    let pending = Path::new(system::PENDING).is_file();
    ensure!(
        source.is_some() ^ pending,
        "Setup is available only from live media or on first boot"
    );
    if source.is_some() {
        system::prepare_live()?;
    }
    let mut wizard = Wizard::new(source.is_some(), source.unwrap_or(0));
    let (w, h) = orbclient::get_display_size().map_err(anyhow::Error::msg)?;
    let mut window = Window::new_flags(
        0,
        0,
        w,
        h,
        "Could OS Setup",
        &[WindowFlag::Async, WindowFlag::Borderless],
    )
    .context("Cannot open the setup window")?;
    let font = Font::find(Some("Sans"), None, None).map_err(|e| anyhow::anyhow!("{e}"))?;
    let background = Image::from_path("/usr/share/ui/login.png").ok().map(|img| {
        let z = (w as f64 / img.width() as f64).max(h as f64 / img.height() as f64);
        img.resize(
            (img.width() as f64 * z).ceil() as u32,
            (img.height() as f64 * z).ceil() as u32,
            ResizeType::Lanczos3,
        )
    });
    let scale = (w as f32 / 1120.0).min(h as f32 / 700.0);
    let offset = (
        ((w as f32 - 1120.0 * scale) * 0.5) as i32,
        ((h as f32 - 700.0 * scale) * 0.5) as i32,
    );
    let mut dirty = true;
    let mut focus = None;
    let mut hover = None;
    let mut controls: Vec<(Action, Area)> = Vec::new();
    let mut mouse = (0, 0);
    let mut button = false;
    let mut pressed = None;
    loop {
        dirty |= wizard.poll();
        if dirty {
            window.set(DEEP);
            if let Some(img) = &background {
                img.roi(&Rect::new(
                    ((img.width() - w) / 2) as i32,
                    ((img.height() - h) / 2) as i32,
                    w,
                    h,
                ))
                .draw(&mut window, 0, 0);
            }
            let mut p = Painter {
                window: &mut window,
                font: &font,
                scale,
                offset,
                controls: Vec::new(),
                focus,
                hover,
            };
            wizard.draw(&mut p);
            controls = p.controls;
            window.sync();
            dirty = false;
        }
        for event in window.events() {
            let hit = |point| {
                controls
                    .iter()
                    .find(|(_, area)| area.hit(point))
                    .map(|(a, _)| *a)
            };
            let mut action = None;
            match event.to_option() {
                EventOption::Mouse(e) => {
                    mouse = (e.x, e.y);
                    let h = hit(mouse);
                    if h != hover {
                        hover = h;
                        dirty = true;
                    }
                }
                EventOption::Button(e) => {
                    if e.left && !button {
                        pressed = hit(mouse);
                    }
                    if button && !e.left {
                        action = pressed.take().filter(|a| Some(*a) == hit(mouse));
                    }
                    button = e.left;
                }
                EventOption::Key(e) if e.pressed => match e.scancode {
                    K_TAB => {
                        if !controls.is_empty() {
                            let next = focus
                                .and_then(|id| controls.iter().position(|(a, _)| *a == id))
                                .map_or(0, |i| (i + 1) % controls.len());
                            focus = Some(controls[next].0);
                            dirty = true;
                        }
                    }
                    K_ESC => {
                        if controls.iter().any(|(a, _)| *a == Action::Back) {
                            action = Some(Action::Back);
                        }
                    }
                    K_ENTER => {
                        if let Some(Action::Field(i)) = focus {
                            action = if i < 3 {
                                Some(Action::Field(i + 1))
                            } else {
                                Some(Action::Next)
                            };
                        } else if let Some(f) = focus {
                            action = controls.iter().any(|(a, _)| *a == f).then_some(f);
                        } else if wizard.page != Page::Confirm
                            && controls.iter().any(|(a, _)| *a == Action::Next)
                        {
                            action = Some(Action::Next);
                        }
                    }
                    K_BKSP => {
                        if let Some(Action::Field(i)) = focus {
                            wizard.fields[i].pop();
                            dirty = true;
                        }
                    }
                    _ => (),
                },
                EventOption::TextInput(e) => {
                    if !e.character.is_control() {
                        if let Some(Action::Field(i)) = focus {
                            if wizard.fields[i].len() < 512 {
                                wizard.fields[i].push(e.character);
                                dirty = true;
                            }
                        }
                    }
                }
                _ => (),
            }
            if let Some(action) = action {
                let before = wizard.page;
                focus = Some(action);
                if wizard.action(action) {
                    return Ok(());
                }
                if wizard.page != before {
                    focus = None;
                    hover = None;
                    controls.clear();
                }
                dirty = true;
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}
