//! main.rs — reads the command line, loads the file, starts the server.

mod db;
mod routes;

use clap::Parser;
use std::{path::PathBuf, sync::Arc};
use tokio::sync::RwLock;

/// A fake REST API from one JSON file. 🦀
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// The JSON file with your fake data
    #[arg(default_value = "mock.json")]
    file: PathBuf,

    /// Port to listen on
    #[arg(short, long, default_value_t = 3000)]
    port: u16,

    /// Wait this many milliseconds before every answer (pretend the network is slow)
    #[arg(short, long, default_value_t = 0)]
    delay: u64,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Print errors in plain words ({e} uses Display, not the ugly Debug form).
    if let Err(e) = run(args).await {
        eprintln!("🦀 oops: {e}");
        std::process::exit(1);
    }
}

async fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let data = db::load(&args.file)?;
    let names: Vec<String> = data.keys().cloned().collect();

    let state = routes::AppState {
        db: Arc::new(RwLock::new(data)),
        delay_ms: args.delay,
    };

    let address = format!("127.0.0.1:{}", args.port);
    let listener = tokio::net::TcpListener::bind(&address).await?;

    println!("🦀 mockingcrab is serving {}", args.file.display());
    for name in &names {
        println!("   http://{address}/{name}");
    }
    println!("   Press Ctrl+C to stop.\n");

    axum::serve(listener, routes::app(state)).await?;
    Ok(())
}