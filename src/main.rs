mod widevine;
mod fairplay;
mod utils;

use clap::{Parser, Subcommand};
use anyhow::Result;
use std::io::{self, Write};

#[derive(Parser)]
#[command(name = "get-drm-info")]
#[command(about = "CLI tool to extract DRM key information from Widevine and Fairplay manifests", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse Widevine/DASH MPD manifest
    Widevine {
        /// URL or file path to MPD manifest
        #[arg(short, long)]
        url: String,
    },
    /// Parse Fairplay/HLS M3U8 manifest
    Fairplay {
        /// URL or file path to M3U8 manifest
        #[arg(short, long)]
        url: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(command) => {
            // Command line mode
            process_command(command).await?;
        }
        None => {
            // Interactive mode (when double-clicked)
            interactive_mode().await?;
        }
    }

    Ok(())
}

async fn interactive_mode() -> Result<()> {
    println!("=== DRM Info Extractor - Interactive Mode ===");
    println!();

    loop {
        println!("Choice:");
        println!("  1. Widevine/DASH (MPD)");
        println!("  2. Fairplay/HLS (M3U8)");
        println!("  0. Exit");
        print!("\nChoice (0-2): ");
        io::stdout().flush()?;

        let mut choice = String::new();
        io::stdin().read_line(&mut choice)?;
        let choice = choice.trim();

        match choice {
            "0" => {
                println!("Goodbye!");
                break;
            }
            "1" => {
                println!();
                print!("Enter URL or path to MPD: ");
                io::stdout().flush()?;
                
                let mut url = String::new();
                io::stdin().read_line(&mut url)?;
                let url = url.trim().to_string();

                if !url.is_empty() {
                    println!();
                    process_command(Commands::Widevine { url }).await?;
                } else {
                    println!("ERROR: URL cannot be empty!");
                }
            }
            "2" => {
                println!();
                print!("Enter URL or path to M3U8: ");
                io::stdout().flush()?;
                
                let mut url = String::new();
                io::stdin().read_line(&mut url)?;
                let url = url.trim().to_string();

                if !url.is_empty() {
                    println!();
                    process_command(Commands::Fairplay { url }).await?;
                } else {
                    println!("ERROR: URL cannot be empty!");
                }
            }
            _ => {
                println!("ERROR: Invalid choice!");
            }
        }

        println!("\n{}", "=".repeat(60));
        println!();
    }

    Ok(())
}

async fn process_command(command: Commands) -> Result<()> {
    match command {
        Commands::Widevine { url } => {
            println!("=== Widevine/DASH Manifest Analysis ===");
            println!("URL: {}\n", url);
            
            match widevine::parse_mpd(&url).await {
                Ok(info) => {
                    println!("DRM Information:");
                    if !info.is_empty() {
                        for (idx, item) in info.iter().enumerate() {
                            println!("\nEntry {}:", idx + 1);
                            println!("  Scheme: {}", item.scheme);
                            if let Some(kid) = &item.default_kid {
                                println!("  Key ID (KID): {}", kid);
                            }
                            if let Some(pssh) = &item.pssh {
                                println!("  PSSH: {}", pssh);
                            }
                        }
                    } else {
                        println!("  No DRM information found");
                    }
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                }
            }
        }
        Commands::Fairplay { url } => {
            println!("=== Fairplay/HLS Manifest Analysis ===");
            println!("URL: {}\n", url);
            
            match fairplay::parse_m3u8(&url).await {
                Ok(info) => {
                    println!("DRM Information:");
                    if !info.is_empty() {
                        for (idx, item) in info.iter().enumerate() {
                            println!("\nEntry {}:", idx + 1);
                            println!("  Method: {}", item.method);
                            if let Some(uri) = &item.uri {
                               println!("  SKD: {}", uri);
                            }
                            if let Some(asset_id) = &item.asset_id {
                                println!("  Asset ID: {}", asset_id);
                            }
                            // if let Some(keyformat) = &item.keyformat {
                            //     println!("  Key Format: {}", keyformat);
                            // }
                            if let Some(iv) = &item.iv {
                                println!("  IV: {}", iv);
                            }
                        }
                    } else {
                        println!("  No DRM information found");
                    }
                }
                Err(e) => {
                    eprintln!("ERROR: {}", e);
                }
            }
        }
    }

    Ok(())
}
