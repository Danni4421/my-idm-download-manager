use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Converts a filename to lowercase kebab-case while preserving the extension.
///
/// e.g. `"My Report (Final).PDF"` -> `"my-report-final.pdf"`
pub fn to_kebab_case(filename: &str) -> String {
    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename);
    let ext = path.extension().and_then(|e| e.to_str());

    let mut stem = slugify(stem);
    if stem.is_empty() {
        stem = "download".to_string();
    }

    match ext {
        Some(ext) if !ext.is_empty() => format!("{}.{}", stem, ext.to_lowercase()),
        _ => stem,
    }
}

fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_was_dash = false;

    for ch in input.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            last_was_dash = false;
        } else if !out.is_empty() && !last_was_dash {
            out.push('-');
            last_was_dash = true;
        }
    }

    while out.ends_with('-') {
        out.pop();
    }

    out
}

pub fn get_category(filename: &str) -> &'static str {
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "pdf" | "doc" | "docx" | "txt" | "rtf" | "epub" | "ppt" | "pptx" | "xls" | "xlsx" | "csv" => "Documents",
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" | "wmv" | "m4v" => "Videos",
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" => "Music",
        "zip" | "tar" | "gz" | "7z" | "rar" | "bz2" | "xz" | "tgz" => "Archives",
        "jpg" | "jpeg" | "png" | "gif" | "svg" | "webp" | "bmp" | "ico" => "Images",
        "deb" | "rpm" | "appimage" | "sh" | "bin" | "exe" | "msi" | "run" => "Programs",
        _ => "Others",
    }
}

pub fn is_incomplete(filename: &str) -> bool {
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    matches!(ext.as_str(), "tmp" | "crdownload" | "part" | "download" | "aria2")
}

pub fn organize_directory(dir: &Path) {
    organize_directory_with_age(dir, MIN_FILE_AGE)
}

/// Files modified more recently than this are left alone, so a browser that is
/// still finalizing a download (it renames its temp file, then keeps touching
/// it for a few seconds) is not disturbed by the watcher.
const MIN_FILE_AGE: Duration = Duration::from_secs(15);

fn organize_directory_with_age(dir: &Path, min_age: Duration) {
    if !dir.exists() || !dir.is_dir() {
        return;
    }

    // Normalize files that are already inside category subfolders.
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                normalize_directory(&path, min_age);
            }
        }
    }

    // Move loose top-level files into their category folder.
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let filename = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };

            if should_skip(&path, filename, min_age) {
                continue;
            }

            let category = get_category(filename);
            let target_dir = dir.join(category);
            if !target_dir.exists() {
                let _ = fs::create_dir_all(&target_dir);
            }

            let target_path = target_dir.join(to_kebab_case(filename));
            if target_path == path {
                continue;
            }
            let target_path = unique_path(&target_path);

            println!(
                "[IDM] Moving {:?} -> {:?}",
                path.file_name().unwrap(),
                target_path.display()
            );
            let _ = fs::rename(&path, &target_path);
        }
    }
}

/// Renames every file below `dir` to kebab-case, preserving folder structure.
fn normalize_directory(dir: &Path, min_age: Duration) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                normalize_directory(&path, min_age);
                continue;
            }
            if !path.is_file() {
                continue;
            }

            let filename = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };

            if should_skip(&path, filename, min_age) {
                continue;
            }

            let target_path = dir.join(to_kebab_case(filename));
            if target_path == path {
                continue;
            }
            let target_path = unique_path(&target_path);

            println!(
                "[IDM] Renaming {:?} -> {:?}",
                path.file_name().unwrap(),
                target_path.display()
            );
            let _ = fs::rename(&path, &target_path);
        }
    }
}

/// Temp/partial files (browser temp files, in-progress downloads) are left alone.
fn should_skip(path: &Path, filename: &str, min_age: Duration) -> bool {
    if is_chrome_temp(filename)
        || filename.starts_with('.')
        || is_incomplete(filename)
    {
        return true;
    }

    if min_age.is_zero() {
        return false;
    }

    match fs::metadata(path).and_then(|m| m.modified()) {
        Ok(modified) => SystemTime::now()
            .duration_since(modified)
            .map(|age| age < min_age)
            .unwrap_or(true),
        Err(_) => true,
    }
}

/// Chrome names in-progress downloads `Unconfirmed <id>.crdownload` and hidden
/// `.com.google.Chrome.*` temp files. These must never be moved or renamed.
fn is_chrome_temp(filename: &str) -> bool {
    filename.starts_with("Unconfirmed ")
        || filename.starts_with(".com.google.Chrome.")
        || filename.ends_with(".crdownload")
}

/// Chrome temp files older than this are leftovers from an aborted download.
const STALE_TEMP_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// Removes abandoned Chrome temp files (`Unconfirmed *.crdownload`, hidden
/// `.com.google.Chrome.*`) older than 24 hours. Returns how many were removed.
pub fn clean_stale_temp_files(dir: &Path) -> usize {
    clean_stale_temp_files_with_age(dir, STALE_TEMP_AGE)
}

fn clean_stale_temp_files_with_age(dir: &Path, min_age: Duration) -> usize {
    if !dir.exists() || !dir.is_dir() {
        return 0;
    }

    let mut removed = 0;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                removed += clean_stale_temp_files_with_age(&path, min_age);
                continue;
            }
            if !path.is_file() {
                continue;
            }

            let filename = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };
            if !is_chrome_temp(filename) {
                continue;
            }

            let old_enough = fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|modified| SystemTime::now().duration_since(modified).ok())
                .map(|age| age >= min_age)
                .unwrap_or(false);
            if !old_enough {
                continue;
            }

            if fs::remove_file(&path).is_ok() {
                println!("[IDM] Removed stale temp file {:?}", path.display());
                removed += 1;
            }
        }
    }

    removed
}

/// Returns an unused path, appending `-1`, `-2`, ... before the extension if needed.
fn unique_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = path.extension().and_then(|e| e.to_str());

    for i in 1u32.. {
        let candidate = match ext {
            Some(ext) if !ext.is_empty() => path.with_file_name(format!("{}-{}.{}", stem, i, ext)),
            _ => path.with_file_name(format!("{}-{}", stem, i)),
        };
        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_matching() {
        assert_eq!(get_category("report.pdf"), "Documents");
        assert_eq!(get_category("movie.mkv"), "Videos");
        assert_eq!(get_category("song.mp3"), "Music");
        assert_eq!(get_category("archive.tar.gz"), "Archives");
        assert_eq!(get_category("image.png"), "Images");
        assert_eq!(get_category("app.AppImage"), "Programs");
        assert_eq!(get_category("unknown.xyz"), "Others");
    }

    #[test]
    fn test_incomplete_files() {
        assert!(is_incomplete("file.crdownload"));
        assert!(is_incomplete("file.part"));
        assert!(is_incomplete("file.tmp"));
        assert!(!is_incomplete("file.pdf"));
    }

    #[test]
    fn test_kebab_case_filenames() {
        assert_eq!(to_kebab_case("My Report (Final).PDF"), "my-report-final.pdf");
        assert_eq!(to_kebab_case("  Hello   World  .TXT"), "hello-world.txt");
        assert_eq!(to_kebab_case("already-kebab.mp4"), "already-kebab.mp4");
        assert_eq!(to_kebab_case("UPPER_CASE_NAME.MKV"), "upper-case-name.mkv");
        assert_eq!(to_kebab_case("archive.tar.gz"), "archive-tar.gz");
        assert_eq!(to_kebab_case("no-extension"), "no-extension");
        assert_eq!(to_kebab_case(""), "download");
    }

    #[test]
    fn test_browser_temp_files_are_skipped() {
        let root = temp_dir("browser-temp");
        fs::write(root.join("Unconfirmed 123456.crdownload"), b"x").unwrap();
        fs::write(root.join(".com.google.Chrome.ABC123"), b"x").unwrap();

        organize_directory_with_age(&root, Duration::ZERO);

        assert!(root.join("Unconfirmed 123456.crdownload").exists());
        assert!(root.join(".com.google.Chrome.ABC123").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_fresh_files_are_left_until_quiescent() {
        let root = temp_dir("debounce");
        let docs = root.join("Documents");
        fs::create_dir_all(&docs).unwrap();
        fs::write(docs.join("Fresh File.txt"), b"x").unwrap();

        // Still being written to / just finalized by another app.
        organize_directory(&root);
        assert!(docs.join("Fresh File.txt").exists());

        // Once old enough, it gets normalized.
        organize_directory_with_age(&root, Duration::ZERO);
        assert!(docs.join("fresh-file.txt").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_clean_removes_only_stale_chrome_temp_files() {
        let root = temp_dir("clean");
        let docs = root.join("Documents");
        fs::create_dir_all(&docs).unwrap();
        fs::write(docs.join("Unconfirmed 123456.crdownload"), b"x").unwrap();
        fs::write(docs.join(".com.google.Chrome.ABC123"), b"x").unwrap();
        fs::write(docs.join("Keep Me.PDF"), b"x").unwrap();

        // Nothing is old enough yet.
        assert_eq!(clean_stale_temp_files(&root), 0);
        assert!(docs.join("Unconfirmed 123456.crdownload").exists());

        // Pretend both temp files are stale.
        assert_eq!(clean_stale_temp_files_with_age(&root, Duration::ZERO), 2);
        assert!(!docs.join("Unconfirmed 123456.crdownload").exists());
        assert!(!docs.join(".com.google.Chrome.ABC123").exists());
        assert!(docs.join("Keep Me.PDF").exists());

        let _ = fs::remove_dir_all(&root);
    }

    fn temp_dir(name: &str) -> PathBuf {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "idm-organizer-test-{}-{}-{}",
            name,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_organize_renames_files_in_category_folders() {
        let root = temp_dir("nested");
        let docs = root.join("Documents");
        fs::create_dir_all(&docs).unwrap();
        fs::write(docs.join("My Report.PDF"), b"x").unwrap();
        fs::write(docs.join(".com.google.Chrome.TEMP1"), b"x").unwrap();

        organize_directory_with_age(&root, Duration::ZERO);

        assert!(docs.join("my-report.pdf").exists());
        assert!(!docs.join("My Report.PDF").exists());
        // Browser temp files must not be touched.
        assert!(docs.join(".com.google.Chrome.TEMP1").exists());

        // A second sweep must be a no-op.
        organize_directory_with_age(&root, Duration::ZERO);
        assert!(docs.join("my-report.pdf").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_organize_avoids_overwriting_on_collision() {
        let root = temp_dir("collision");
        let docs = root.join("Documents");
        fs::create_dir_all(&docs).unwrap();
        fs::write(docs.join("My File.txt"), b"a").unwrap();
        fs::write(docs.join("my-file.txt"), b"b").unwrap();

        organize_directory_with_age(&root, Duration::ZERO);

        assert!(docs.join("my-file.txt").exists());
        assert!(docs.join("my-file-1.txt").exists());
        assert!(!docs.join("My File.txt").exists());

        let _ = fs::remove_dir_all(&root);
    }
}
