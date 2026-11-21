mod commands;
mod config;
mod downloader;
mod organizer;

use commands::activate::handle_activate;
use commands::clean::handle_clean;
use commands::config::handle_config;
use commands::download::handle_download;
use commands::organize::handle_organize;
use config::load_config;
use std::env;

fn print_usage() {
    println!("IDM Download Manager for Linux (Rust)\n");
    println!("Usage:");
    println!("  idm config [--dir <PATH>] [--chunks <N>]  Set configuration options");
    println!("  idm activate | watch                       Start watcher daemon for auto-organizing Downloads");
    println!("  idm download <URL>                         Download file & auto-categorize");
    println!("  idm organize                               Run 1-shot organization sweep");
    println!("  idm clean                                  Remove abandoned Chrome temp downloads (>24h)");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let config = load_config();

    if args.len() < 2 {
        print_usage();
        return Ok(());
    }

    match args[1].as_str() {
        "config" => handle_config(config, &args)?,
        "activate" | "watch" => handle_activate(&config, &args).await?,
        "download" => handle_download(&config, &args).await?,
        "organize" => handle_organize(&config)?,
        "clean" => handle_clean(&config)?,
        _ => print_usage(),
    }

    Ok(())
}
