use crate::config::Config;
use crate::downloader::download_url;

pub async fn handle_download(config: &Config, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let url = match args.get(2) {
        Some(u) => u,
        None => {
            eprintln!("Error: URL required for download command");
            std::process::exit(1);
        }
    };
    download_url(url, &config.download_dir, config.num_chunks).await?;
    Ok(())
}
