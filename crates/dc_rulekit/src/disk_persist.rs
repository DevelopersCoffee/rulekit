use crate::error::{Result, RulekitError};
use std::fs;
use std::path::Path;

fn store_io_err(err: impl std::fmt::Display) -> RulekitError {
    RulekitError::StoreError {
        message: err.to_string(),
    }
}

/// Read entire file as UTF-8 (maps I/O errors to [`RulekitError::StoreError`]).
pub(crate) fn read_text_file(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(store_io_err)
}

/// Write UTF-8 text, creating parent directories when needed (same rules as store/proposal persist).
pub(crate) fn write_text_file(path: &Path, data: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(store_io_err)?;
        }
    }
    fs::write(path, data).map_err(store_io_err)?;
    Ok(())
}
