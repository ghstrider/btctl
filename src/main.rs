use clap::Parser;

#[derive(Parser)]
#[command(name = "btctl", about = "Bluetooth device manager with web UI")]
struct Cli {
    /// Port for the web server
    #[arg(short, long, default_value_t = 3391)]
    port: u16,

    /// Bind address
    #[arg(short, long, default_value = "0.0.0.0")]
    bind: String,
}

#[tokio::main]
async fn main() {
    let _cli = Cli::parse();
    println!("btctl v{}", env!("CARGO_PKG_VERSION"));
    // TODO: start server
}
