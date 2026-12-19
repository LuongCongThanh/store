use crate::{config, state, Value};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tempfile::NamedTempFile;

pub struct Ticket {
    pub file: PathBuf,
    pub data: Value,
    snapshot: Vec<u8>,
}
impl Ticket {
    pub fn load(key: &str, config: &Value) -> Result<Self, String> {
        let root = config::string(config, "/paths/state");
        let file = std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(root)
            .join(key.to_lowercase())
            .join("state.json");
        let snapshot = match fs::read(&file) {
            Ok(v) => v,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Ok(Self {
                    file,
                    data: Value::Null,
                    snapshot: vec![],
                })
            }
            Err(e) => return Err(format!("Cannot read {}: {e}", file.display())),
        };
        let data: Value = serde_json::from_slice(&snapshot)
            .map_err(|_| format!("Invalid JSON in {}", file.display()))?;
        config::version(&data, "state.json")?;
        state::validate_shape(&data)?;
        Ok(Self {
            file,
            data,
            snapshot,
        })
    }
    pub fn save(&self) -> Result<(), String> {
        config::version(&self.data, "state.json")?;
        state::validate_shape(&self.data)?;
        let lock = self.file.with_extension("json.lock");
        let mut handle = fs::File::create_new(&lock).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => format!(
                "State conflict: {} is held. Check the writer PID and retry after it finishes.",
                lock.display()
            ),
            // Windows also says so while the lock of a writer that just finished is being deleted.
            ErrorKind::PermissionDenied if cfg!(windows) => format!(
                "State conflict: cannot create {}: {e}. Retry; if it stays, check the folder's permissions.",
                lock.display()
            ),
            _ => format!("{}: {e}", lock.display()),
        })?;
        // All exits after exclusive creation release only our own lock.
        let guard = Lock(lock);
        write!(handle, "{}", std::process::id()).map_err(|e| e.to_string())?;
        drop(handle);
        if fs::read(&self.file).map_err(|e| e.to_string())? != self.snapshot {
            return Err(format!(
                "State conflict: {} changed. Re-read state and retry.",
                self.file.display()
            ));
        }
        let result = atomic(&self.file, &self.data);
        drop(guard);
        result
    }
}
struct Lock(PathBuf);
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn atomic(path: &Path, data: &Value) -> Result<(), String> {
    let mut tmp = NamedTempFile::new_in(path.parent().unwrap()).map_err(|e| e.to_string())?;
    if let Ok(meta) = fs::metadata(path) {
        tmp.as_file()
            .set_permissions(meta.permissions())
            .map_err(|e| e.to_string())?;
    }
    serde_json::to_writer_pretty(&mut tmp, data).map_err(|e| e.to_string())?;
    tmp.write_all(b"\n")
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    persist(tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}
/// Windows refuses to replace a file while a reader, a virus scanner or an indexer has it open, usually for milliseconds.
fn persist(mut tmp: NamedTempFile, path: &Path) -> std::io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match tmp.persist(path) {
            Ok(_) => return Ok(()),
            Err(e)
                if cfg!(windows)
                    && e.error.kind() == ErrorKind::PermissionDenied
                    && Instant::now() < deadline =>
            {
                tmp = e.file;
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(e.error),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[cfg(windows)]
    #[test]
    fn a_write_waits_for_a_program_that_has_the_file_open() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("state.json");
        fs::write(&file, "{}").unwrap();
        // Shares reading only, so the file cannot be replaced while it is open.
        let open = || fs::OpenOptions::new().read(true).share_mode(1).open(&file);
        let reader = open().unwrap();
        let closer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(reader);
        });
        atomic(&file, &json!({"phase":"plan"})).unwrap();
        closer.join().unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("plan"));

        let _reader = open().unwrap();
        assert!(atomic(&file, &json!({})).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    #[test]
    fn stale_snapshot_and_foreign_lock() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("state.json");
        let lock = dir.path().join("state.json.lock");
        let t = Ticket {
            file: file.clone(),
            snapshot: b"{}".to_vec(),
            data: json!({"phase":"plan"}),
        };
        fs::write(&file, "{}").unwrap();
        fs::write(&lock, "other").unwrap();
        assert!(t.save().is_err());
        assert_eq!(fs::read_to_string(&lock).unwrap(), "other");
        fs::remove_file(&lock).unwrap();
        t.save().unwrap();
        assert!(t.save().unwrap_err().contains("conflict"));
        assert!(!lock.exists());
    }
}
