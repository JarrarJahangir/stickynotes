//! Saving the notes so that a crash or power cut cannot lose them.

use crate::model::{State, VERSION};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Loaded {
    pub state: State,
    /// The main file was damaged or gone, and something else was used.
    pub recovered: bool,
}

#[derive(Debug)]
pub enum LoadError {
    NewerVersion,
    Io(io::Error),
}

enum Read {
    Ok(State),
    Missing,
    Damaged,
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn read(path: &Path) -> Result<Read, LoadError> {
    #[derive(serde::Deserialize)]
    struct Probe {
        version: u32,
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Read::Missing),
        Err(e) => return Err(LoadError::Io(e)),
    };
    if serde_json::from_slice::<Probe>(&bytes).is_ok_and(|p| p.version > VERSION) {
        return Err(LoadError::NewerVersion);
    }
    Ok(serde_json::from_slice(&bytes).map_or(Read::Damaged, Read::Ok))
}

pub fn load(path: &Path, now: i64) -> Result<Loaded, LoadError> {
    let damaged = match read(path)? {
        Read::Ok(state) => return Ok(Loaded { state, recovered: false }),
        Read::Missing => false,
        Read::Damaged => true,
    };
    if damaged {
        // Set it aside so that the next save cannot overwrite it.
        fs::rename(path, with_suffix(path, &format!(".corrupt-{now}"))).map_err(LoadError::Io)?;
    }
    Ok(match read(&with_suffix(path, ".bak"))? {
        Read::Ok(state) => Loaded { state, recovered: true },
        _ => Loaded { state: State::default(), recovered: damaged },
    })
}

pub fn save(path: &Path, state: &State) -> io::Result<()> {
    // Only a readable file is worth keeping as the backup.
    if matches!(read(path), Ok(Read::Ok(_))) {
        fs::copy(path, with_suffix(path, ".bak"))?;
    }
    let tmp = with_suffix(path, ".tmp");
    let mut file = File::create(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(state)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::State;

    fn dir() -> (tempfile::TempDir, std::path::PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("notes.json");
        (d, p)
    }

    #[test]
    fn saved_notes_load_again() {
        let (_d, p) = dir();
        let mut s = State::default();
        s.next_id = 3;
        save(&p, &s).unwrap();
        let l = load(&p, 0).unwrap();
        assert_eq!(l.state, s);
        assert!(!l.recovered);
    }

    #[test]
    fn damaged_file_falls_back_to_backup_and_is_kept() {
        let (d, p) = dir();
        let mut s = State::default();
        s.next_id = 7;
        save(&p, &s).unwrap();
        save(&p, &s).unwrap();
        std::fs::write(&p, "{\"vers").unwrap();
        let l = load(&p, 500).unwrap();
        assert!(l.recovered);
        assert_eq!(l.state.next_id, 7);
        assert!(d.path().join("notes.json.corrupt-500").exists());
    }

    #[test]
    fn damaged_file_without_backup_is_kept_and_reported() {
        let (d, p) = dir();
        std::fs::write(&p, "junk").unwrap();
        let l = load(&p, 9).unwrap();
        assert!(l.recovered && l.state.notes.is_empty());
        assert!(d.path().join("notes.json.corrupt-9").exists());
    }

    #[test]
    fn missing_file_is_an_empty_start() {
        let (_d, p) = dir();
        let l = load(&p, 0).unwrap();
        assert!(!l.recovered && l.state.notes.is_empty());
    }

    #[test]
    fn newer_version_is_refused_and_untouched() {
        let (_d, p) = dir();
        let mut s = State::default();
        s.version = 2;
        save(&p, &s).unwrap();
        assert!(matches!(load(&p, 0), Err(LoadError::NewerVersion)));
        assert!(p.exists());
    }
}
