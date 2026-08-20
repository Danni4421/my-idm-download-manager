use crate::config::Config;
use crate::organizer::organize_directory;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use tokio::time::sleep;

pub async fn handle_activate(config: &Config, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let dir = if args.len() > 2 && args[2] == "--dir" && args.len() > 3 {
        PathBuf::from(&args[3])
    } else {
        config.download_dir.clone()
    };
    fs::create_dir_all(&dir)?;
    println!("[IDM] Activating watcher daemon on {} (Ctrl+C to stop)...", dir.display());
    loop {
        organize_directory(&dir);
        sleep(Duration::from_secs(2)).await;
    }
}
