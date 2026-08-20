use crate::config::Config;
use crate::downloader::download_url;

pub async fn handle_download(config: &Config, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if args.len() < 3 {
        println!("Error: URL required for download command");
        return Ok(());
    }
    let url = &args[2];
    download_url(url, &config.download_dir, config.num_chunks).await?;
    Ok(())
}
