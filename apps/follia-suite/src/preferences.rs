use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Accent {
    #[default]
    Lagoon,
    Iris,
    Amber,
}

impl Accent {
    pub const ALL: [Self; 3] = [Self::Lagoon, Self::Iris, Self::Amber];
    pub fn name(self) -> &'static str {
        match self {
            Self::Lagoon => "Lagoon",
            Self::Iris => "Iris",
            Self::Amber => "Amber",
        }
    }
}

pub fn state_dir() -> io::Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(".config/could-os"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No home directory"))
}

pub fn read_accent(dir: &Path) -> Accent {
    let Ok(file) = fs::File::open(dir.join("apps-accent")) else {
        return Accent::default();
    };
    let mut text = String::new();
    if file.take(32).read_to_string(&mut text).is_ok() {
        if let Some(accent) = Accent::ALL.into_iter().find(|a| a.name() == text.trim()) {
            return accent;
        }
    }
    Accent::default()
}

pub fn write_accent(dir: &Path, accent: Accent) -> io::Result<()> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    fs::create_dir_all(dir)?;
    let destination = dir.join("apps-accent");
    let (path, mut file) = loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".apps-accent-{}-{n}", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => break (path, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let result = file
        .write_all(accent.name().as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&path, destination));
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_setting_falls_back_and_selection_survives_reload() {
        let dir = std::env::temp_dir().join(format!("could-accent-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert_eq!(read_accent(&dir), Accent::Lagoon);
        write_accent(&dir, Accent::Iris).unwrap();
        write_accent(&dir, Accent::Amber).unwrap();
        assert_eq!(read_accent(&dir), Accent::Amber);
        fs::write(dir.join("apps-accent"), "not-a-theme").unwrap();
        assert_eq!(read_accent(&dir), Accent::Lagoon);
        fs::remove_dir_all(dir).unwrap();
    }
}
