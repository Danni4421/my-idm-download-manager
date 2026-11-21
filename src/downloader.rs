use futures_util::StreamExt;
use reqwest::header::{CONTENT_LENGTH, RANGE};
use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::organizer::{get_category, to_kebab_case};

/// Extract filename from URL, falling back to "download.file".
pub fn filename_from_url(url: &str) -> String {
    let path_part = url
        .split('?')
        .next()
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("");

    let raw = path_part
        .split('/')
        .skip(3) // skip "http:" / "https:", "", "host:port"
        .filter(|s| !s.is_empty())
        .last()
        .unwrap_or("download.file");

    to_kebab_case(&percent_decode(raw))
}

pub async fn download_url(url: &str, target_dir: &Path, num_chunks: usize) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let res = client.get(url).send().await?.error_for_status()?;

    let filename = filename_from_url(url);
    let category = get_category(&filename);
    let dest_dir = target_dir.join(category);
    fs::create_dir_all(&dest_dir)?;
    let dest_file = dest_dir.join(&filename);

    let content_len = res
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    let accept_ranges = res
        .headers()
        .get("accept-ranges")
        .and_then(|v| v.to_str().ok())
        .map(|s| s == "bytes")
        .unwrap_or(false);

    println!("[IDM] Downloading {} -> {}", url, dest_file.display());

    if accept_ranges && content_len > 1_000_000 && num_chunks > 1 {
        println!("[IDM] Server supports range requests. Using {} chunk tasks (Total: {} bytes)...", num_chunks, content_len);

        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&dest_file)?;
        file.set_len(content_len)?;
        drop(file);

        let shared_file = Arc::new(Mutex::new(
            OpenOptions::new().write(true).open(&dest_file)?,
        ));

        let chunk_size = content_len / num_chunks as u64;
        let mut tasks = Vec::new();

        for i in 0..num_chunks {
            let start = i as u64 * chunk_size;
            let end = if i == num_chunks - 1 {
                content_len - 1
            } else {
                (i as u64 + 1) * chunk_size - 1
            };

            let client = client.clone();
            let url = url.to_string();
            let file_handle = Arc::clone(&shared_file);

            tasks.push(tokio::spawn(async move {
                let range_header = format!("bytes={}-{}", start, end);
                let resp = client.get(&url).header(RANGE, range_header).send().await
                    .map_err(|e| e.to_string())?;
                let mut stream = resp.bytes_stream();
                let mut current_offset = start;

                while let Some(chunk_result) = stream.next().await {
                    let chunk = chunk_result.map_err(|e| e.to_string())?;
                    let mut lock = file_handle.lock().await;
                    lock.seek(SeekFrom::Start(current_offset)).map_err(|e| e.to_string())?;
                    lock.write_all(&chunk).map_err(|e| e.to_string())?;
                    current_offset += chunk.len() as u64;
                }
                Ok::<(), String>(())
            }));
        }

        for task in tasks {
            task.await?.map_err(|e| e.clone())?;
        }
        println!("[IDM] Multi-part download complete!");
    } else {
        println!("[IDM] Downloading single stream...");
        let mut file = File::create(&dest_file)?;
        let mut stream = res.bytes_stream();
        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result?;
            file.write_all(&chunk)?;
        }
        println!("[IDM] Download complete!");
    }

    Ok(())
}

/// Decodes `%XX` escapes so names like `my%20file.pdf` become `my file.pdf`.
fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2])) {
                decoded.push(high * 16 + low);
                i += 3;
                continue;
            }
        }
        decoded.push(bytes[i]);
        i += 1;
    }

    String::from_utf8_lossy(&decoded).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filename_from_url() {
        assert_eq!(
            filename_from_url("https://example.com/path/My%20Document%20v1.pdf?query=1"),
            "my-document-v1.pdf"
        );
        assert_eq!(filename_from_url("https://example.com/"), "download.file");
    }

    #[test]
    fn test_percent_decode() {
        assert_eq!(percent_decode("hello%20world"), "hello world");
        assert_eq!(percent_decode("plain_text.txt"), "plain_text.txt");
        assert_eq!(percent_decode("invalid%2"), "invalid%2");
        assert_eq!(percent_decode("invalid%zz"), "invalid%zz");
    }
}

