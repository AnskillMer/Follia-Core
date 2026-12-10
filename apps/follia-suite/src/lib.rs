pub mod calculator;
pub mod preferences;

use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAX_TEXT_BYTES: u64 = 1024 * 1024;
static TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: OsString,
    pub path: PathBuf,
    pub is_dir: bool,
}

pub struct Browser {
    pub current: PathBuf,
    pub entries: Vec<Entry>,
    pub selected: usize,
    pub show_hidden: bool,
    history: Vec<PathBuf>,
    history_index: usize,
}

impl Browser {
    pub fn new(path: &Path) -> io::Result<Self> {
        let current = fs::canonicalize(path)?;
        let entries = list(&current, false)?;
        Ok(Self {
            history: vec![current.clone()],
            history_index: 0,
            current,
            entries,
            selected: 0,
            show_hidden: false,
        })
    }

    pub fn navigate(&mut self, path: &Path) -> io::Result<()> {
        let current = fs::canonicalize(path)?;
        let entries = list(&current, self.show_hidden)?;
        if current != self.current {
            self.history.truncate(self.history_index + 1);
            self.history.push(current.clone());
            self.history_index += 1;
        }
        self.current = current;
        self.entries = entries;
        self.selected = 0;
        Ok(())
    }

    pub fn travel(&mut self, offset: isize) -> io::Result<()> {
        let index = self.history_index as isize + offset;
        if index < 0 || index as usize >= self.history.len() {
            return Ok(());
        }
        let current = self.history[index as usize].clone();
        let entries = list(&current, self.show_hidden)?;
        self.history_index = index as usize;
        self.current = current;
        self.entries = entries;
        self.selected = 0;
        Ok(())
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        self.entries = list(&self.current, self.show_hidden)?;
        self.selected = self.selected.min(self.entries.len().saturating_sub(1));
        Ok(())
    }

    pub fn toggle_hidden(&mut self) -> io::Result<()> {
        let show_hidden = !self.show_hidden;
        let entries = list(&self.current, show_hidden)?;
        self.show_hidden = show_hidden;
        self.entries = entries;
        self.selected = 0;
        Ok(())
    }
}

fn list(path: &Path, show_hidden: bool) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for result in fs::read_dir(path)? {
        let item = result?;
        let name = item.file_name();
        if !show_hidden && name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path = item.path();
        let is_dir = path.is_dir();
        entries.push(Entry { name, path, is_dir });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| {
                a.name
                    .to_string_lossy()
                    .to_lowercase()
                    .cmp(&b.name.to_string_lossy().to_lowercase())
            })
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(entries)
}

#[derive(Clone, Copy)]
struct Change {
    at: usize,
    removed: Option<char>,
    inserted: Option<char>,
}

pub struct Document {
    pub text: String,
    pub cursor: usize,
    pub path: Option<PathBuf>,
    saved: Option<Vec<u8>>,
    undo: Vec<Change>,
    redo: Vec<Change>,
}

impl Document {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            path: None,
            saved: None,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
    pub fn open(path: &Path) -> io::Result<Self> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.file_type().is_file() || metadata.len() > MAX_TEXT_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Choose a regular text file up to 1 MiB",
            ));
        }
        let bytes = read_limited(path)?;
        if bytes.len() as u64 > MAX_TEXT_BYTES || bytes.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "This is not a supported text file",
            ));
        }
        let text = String::from_utf8(bytes.clone())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "The file is not UTF-8"))?;
        Ok(Self {
            text,
            cursor: 0,
            path: Some(path.to_path_buf()),
            saved: Some(bytes),
            undo: Vec::new(),
            redo: Vec::new(),
        })
    }
    pub fn dirty(&self) -> bool {
        self.saved.as_deref().unwrap_or(b"") != self.text.as_bytes()
    }
    fn apply(&mut self, change: Change) {
        let end = change.at + change.removed.map_or(0, char::len_utf8);
        self.text.replace_range(
            change.at..end,
            change
                .inserted
                .map(|ch| ch.to_string())
                .as_deref()
                .unwrap_or(""),
        );
        self.cursor = change.at + change.inserted.map_or(0, char::len_utf8);
    }

    fn change(&mut self, change: Change) {
        self.apply(change);
        if self.undo.len() >= 512 {
            self.undo.remove(0);
        }
        self.undo.push(change);
        self.redo.clear();
    }

    pub fn insert(&mut self, c: char) {
        if self.text.len() + c.len_utf8() <= MAX_TEXT_BYTES as usize {
            self.change(Change {
                at: self.cursor,
                removed: None,
                inserted: Some(c),
            });
        }
    }

    pub fn backspace(&mut self) {
        if let Some((at, c)) = self.text[..self.cursor].char_indices().next_back() {
            self.change(Change {
                at,
                removed: Some(c),
                inserted: None,
            });
        }
    }

    pub fn delete(&mut self) {
        if let Some(c) = self.text[self.cursor..].chars().next() {
            self.change(Change {
                at: self.cursor,
                removed: Some(c),
                inserted: None,
            });
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(change) = self.undo.pop() else {
            return false;
        };
        self.apply(Change {
            at: change.at,
            removed: change.inserted,
            inserted: change.removed,
        });
        self.redo.push(change);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(change) = self.redo.pop() else {
            return false;
        };
        self.apply(change);
        self.undo.push(change);
        true
    }

    pub fn find_next(&mut self, query: &str) -> bool {
        if query.is_empty() {
            return false;
        }
        let next = self.text[self.cursor..]
            .chars()
            .next()
            .map_or(self.cursor, |c| self.cursor + c.len_utf8());
        match self.text[next..]
            .find(query)
            .map(|offset| next + offset)
            .or_else(|| self.text.find(query))
        {
            Some(at) => {
                self.cursor = at;
                true
            }
            None => false,
        }
    }
    pub fn left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.text[..self.cursor]
                .char_indices()
                .next_back()
                .unwrap()
                .0;
        }
    }
    pub fn right(&mut self) {
        if let Some(c) = self.text[self.cursor..].chars().next() {
            self.cursor += c.len_utf8();
        }
    }
    pub fn save(&mut self, path: &Path) -> io::Result<()> {
        let same_path = self.path.as_deref() == Some(path);
        let original = if same_path { self.saved.as_ref() } else { None };
        match (fs::symlink_metadata(path), original) {
            (Ok(meta), Some(bytes))
                if meta.file_type().is_file() && read_limited(path)? == *bytes =>
            {
                ()
            }
            (Err(err), None) if err.kind() == io::ErrorKind::NotFound => (),
            (Ok(_), _) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "File exists or changed since opening",
                ))
            }
            (Err(err), _) => return Err(err),
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut tmp;
        let tmp_path;
        loop {
            let n = TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let candidate = parent.join(format!(".follia-{}-{}.tmp", std::process::id(), n));
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate)
            {
                Ok(file) => {
                    tmp = file;
                    tmp_path = candidate;
                    break;
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        let result = (|| {
            if let Ok(meta) = fs::symlink_metadata(path) {
                fs::set_permissions(&tmp_path, meta.permissions())?;
            }
            tmp.write_all(self.text.as_bytes())?;
            tmp.sync_all()?;
            drop(tmp);
            if original.is_none() {
                fs::hard_link(&tmp_path, path)?;
                let _ = fs::remove_file(&tmp_path);
            } else {
                // Recheck immediately before replacing the existing file.
                let meta = fs::symlink_metadata(path)?;
                if !meta.file_type().is_file() || read_limited(path)? != *original.unwrap() {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "File changed since opening",
                    ));
                }
                fs::rename(&tmp_path, path)?;
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
        result?;
        self.path = Some(path.to_path_buf());
        self.saved = Some(self.text.as_bytes().to_vec());
        Ok(())
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

fn read_limited(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_TEXT_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_TEXT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "File exceeds 1 MiB",
        ));
    }
    Ok(bytes)
}

#[cfg(target_os = "redox")]
pub mod ui;

#[cfg(test)]
mod tests {
    use super::*;
    fn temp() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "follia-test-{}-{}",
            std::process::id(),
            TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }
    #[test]
    fn browser_navigation_and_hidden_files() {
        let root = temp();
        fs::create_dir(root.join("folder")).unwrap();
        fs::write(root.join("a.txt"), "a").unwrap();
        fs::write(root.join(".hidden"), "h").unwrap();
        let mut b = Browser::new(&root).unwrap();
        assert_eq!(b.entries.len(), 2);
        assert!(b.entries[0].is_dir);
        b.navigate(&root.join("folder")).unwrap();
        b.travel(-1).unwrap();
        assert_eq!(b.current, fs::canonicalize(&root).unwrap());
        b.toggle_hidden().unwrap();
        assert_eq!(b.entries.len(), 3);
        b.travel(1).unwrap();
        assert!(b.current.ends_with("folder"));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn text_edits_are_unicode_safe() {
        let mut d = Document::new();
        d.insert('я');
        d.insert('a');
        d.left();
        d.insert('🙂');
        d.backspace();
        d.delete();
        assert_eq!(d.text, "я");
        assert_eq!(d.cursor, "я".len());
    }
    #[test]
    fn save_refuses_changed_or_existing_files() {
        let root = temp();
        let path = root.join("note.txt");
        fs::write(&path, "original").unwrap();
        let mut doc = Document::open(&path).unwrap();
        doc.insert('!');
        fs::write(&path, "external").unwrap();
        assert!(doc.save(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "external");
        let mut new = Document::new();
        new.insert('a');
        assert!(new.save(&path).is_err());
        let fresh = root.join("fresh.txt");
        new.save(&fresh).unwrap();
        assert_eq!(fs::read_to_string(&fresh).unwrap(), "a");
        assert!(!new.dirty());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn save_updates_an_unchanged_file() {
        let root = temp();
        let path = root.join("note.txt");
        fs::write(&path, "hello").unwrap();
        let mut doc = Document::open(&path).unwrap();
        doc.right();
        doc.insert('я');
        doc.save(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "hяello");
        assert!(!doc.dirty());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn rejects_binary_and_symlink() {
        let root = temp();
        let path = root.join("data");
        fs::write(&path, b"a\0b").unwrap();
        assert!(Document::open(&path).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&path, root.join("link")).unwrap();
            assert!(Document::open(&root.join("link")).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn editor_undo_redo_and_search_preserve_unicode() {
        let mut doc = Document::new();
        for c in "éx é".chars() {
            doc.insert(c);
        }
        assert!(doc.find_next("é"));
        assert_eq!(doc.cursor, 0);
        doc.delete();
        assert_eq!(doc.text, "x é");
        assert!(doc.undo());
        assert_eq!(doc.text, "éx é");
        assert!(doc.redo());
        assert_eq!(doc.text, "x é");
        doc.insert('あ');
        assert!(!doc.redo());
        assert_eq!(doc.text, "あx é");
    }
}
