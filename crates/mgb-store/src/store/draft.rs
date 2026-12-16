use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn record_bytes(path: &Path, value: &impl Serialize) -> Result<Vec<u8>, String> {
    if path.extension().is_some_and(|e| e == "toml") {
        toml::to_string_pretty(value)
            .map(String::into_bytes)
            .map_err(|e| e.to_string())
    } else {
        serde_json::to_vec_pretty(value).map_err(|e| e.to_string())
    }
}
pub fn read_draft<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    if path.extension().is_some_and(|e| e == "toml") {
        toml::from_str(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    } else {
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())
    }
}
pub fn write_draft<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    write_atomic(path, &record_bytes(path, value)?)
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    write_file(path, bytes, true).map(|_| ())
}

pub fn write_new_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if create_record(path, bytes)? {
        Ok(())
    } else {
        Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists).to_string())
    }
}

/// Returns false only when another writer already published the destination.
pub(super) fn create_record(path: &Path, bytes: &[u8]) -> Result<bool, String> {
    write_file(path, bytes, false)
}

fn write_file(path: &Path, bytes: &[u8], replace: bool) -> Result<bool, String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or("destination needs a filename")?
        .to_string_lossy();
    let temporary = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|e| e.to_string())?;
    let result = (|| {
        #[cfg(test)]
        if !replace {
            super::run_cache::cache_crash_boundary("before_write");
        }
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())?;
        drop(file);
        if replace {
            fs::rename(&temporary, path).map_err(|e| e.to_string())?;
            Ok(true)
        } else {
            #[cfg(test)]
            super::run_cache::cache_crash_boundary("before_link");
            let published = match fs::hard_link(&temporary, path) {
                Ok(()) => true,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(e) => return Err(e.to_string()),
            };
            #[cfg(test)]
            super::run_cache::cache_crash_boundary("after_link");
            fs::remove_file(&temporary).map_err(|e| e.to_string())?;
            if published {
                super::sync_directory(parent)?;
            }
            Ok(published)
        }
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
