#[cfg(feature = "api")]
mod api;
#[cfg(feature = "api")]
mod chat;
mod core;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let address = std::env::var("RUSTIQ_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());
    #[cfg(feature = "api")]
    api::serve(&address).await?;
    #[cfg(not(feature = "api"))]
    println!("Rust.iq core ready; enable the `api` feature to start HTTP service at {address}");
    Ok(())
}

