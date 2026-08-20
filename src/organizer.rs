use std::fs;
use std::path::Path;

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
    if !dir.exists() || !dir.is_dir() {
        return;
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let filename = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n,
                    None => continue,
                };

                if is_incomplete(filename) {
                    continue;
                }

                let category = get_category(filename);
                let target_dir = dir.join(category);
                if !target_dir.exists() {
                    let _ = fs::create_dir_all(&target_dir);
                }

                let target_path = target_dir.join(filename);
                if target_path != path {
                    println!("[IDM] Moving {:?} -> {:?}", path.file_name().unwrap(), target_dir.display());
                    let _ = fs::rename(&path, &target_path);
                }
            }
        }
    }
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
}
