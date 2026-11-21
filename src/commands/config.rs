use crate::config::{save_config, Config};
use std::path::PathBuf;

pub fn handle_config(mut config: Config, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => {
                if i + 1 < args.len() {
                    config.download_dir = PathBuf::from(&args[i + 1]);
                    i += 1;
                }
            }
            "--chunks" => {
                if i + 1 < args.len() {
                    match args[i + 1].parse::<usize>() {
                        Ok(c) if c > 0 => config.num_chunks = c,
                        _ => eprintln!("[IDM] Warning: --chunks requires positive integer, ignoring"),
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    save_config(&config)?;
    println!("[IDM] Config updated: download_dir={}, chunks={}", config.download_dir.display(), config.num_chunks);
    Ok(())
}
