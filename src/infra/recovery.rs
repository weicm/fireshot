use std::path::{Path, PathBuf};

const TEMP_FILE_EXTENSIONS: [&str; 3] = ["tmp", "partial", "pending"];
const PARTIAL_MEDIA_SUFFIXES: [&str; 2] = [".partial.mp4", ".partial.gif"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryRecord {
    pub run_id: String,
    pub scanned_entries: u64,
    pub temp_files_found: u64,
    pub temp_files_cleaned: u64,
    pub finalize_attempted: u64,
    pub finalize_succeeded: u64,
    pub failures: Vec<PathBuf>,
}

impl RecoveryRecord {
    pub fn to_summary_line(&self) -> String {
        format!(
            "run_id={}; scanned_entries={}; temp_files_found={}; temp_files_cleaned={}; finalize_attempted={}; finalize_succeeded={}; failures={}",
            self.run_id,
            self.scanned_entries,
            self.temp_files_found,
            self.temp_files_cleaned,
            self.finalize_attempted,
            self.finalize_succeeded,
            self.failures.len()
        )
    }
}

pub fn recover_temp_artifacts(root: &Path, run_id: &str) -> std::io::Result<RecoveryRecord> {
    let mut files = Vec::new();
    walk_files(root, &mut files)?;

    let mut record = RecoveryRecord {
        run_id: run_id.to_string(),
        scanned_entries: 0,
        temp_files_found: 0,
        temp_files_cleaned: 0,
        finalize_attempted: 0,
        finalize_succeeded: 0,
        failures: Vec::new(),
    };

    for path in files {
        record.scanned_entries += 1;
        if !path_matches_run(path.as_path(), run_id) {
            continue;
        }
        if let Some(finalized_path) = build_finalized_media_path(path.as_path()) {
            record.temp_files_found += 1;
            record.finalize_attempted += 1;
            match std::fs::rename(path.as_path(), finalized_path.as_path()) {
                Ok(()) => {
                    record.finalize_succeeded += 1;
                    record.temp_files_cleaned += 1;
                }
                Err(_) => record.failures.push(path.clone()),
            }
            continue;
        }
        if is_temporary_file(path.as_path()) {
            record.temp_files_found += 1;
            match std::fs::remove_file(path.as_path()) {
                Ok(()) => record.temp_files_cleaned += 1,
                Err(_) => record.failures.push(path.clone()),
            }
        }
    }

    Ok(record)
}

fn walk_files(root: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if !root.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk_files(path.as_path(), files)?;
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

fn path_matches_run(path: &Path, run_id: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.contains(run_id))
        .unwrap_or(false)
}

fn is_temporary_file(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str());
    if let Some(extension) = extension {
        if TEMP_FILE_EXTENSIONS.contains(&extension) {
            return true;
        }
    }

    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.contains(".tmp."))
        .unwrap_or(false)
}

fn build_finalized_media_path(path: &Path) -> Option<PathBuf> {
    let file_name = path.file_name()?.to_str()?;
    for suffix in PARTIAL_MEDIA_SUFFIXES {
        if file_name.ends_with(suffix) {
            let finalized_name = file_name.replacen(".partial", "", 1);
            return Some(path.with_file_name(finalized_name));
        }
    }
    None
}
