use crate::config::Config;
use crate::organizer::organize_directory;

pub fn handle_organize(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    organize_directory(&config.download_dir);
    println!("[IDM] Organised directory {}", config.download_dir.display());
    Ok(())
}
