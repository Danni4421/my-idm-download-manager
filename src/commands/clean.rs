use crate::config::Config;
use crate::organizer::clean_stale_temp_files;

pub fn handle_clean(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let removed = clean_stale_temp_files(&config.download_dir);
    println!(
        "[IDM] Removed {} stale Chrome temp file(s) from {}",
        removed,
        config.download_dir.display()
    );
    Ok(())
}
