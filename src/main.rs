#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let address = std::env::var("RUSTIQ_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());
    #[cfg(feature = "api")]
    rust_iq::api::serve(&address).await?;
    #[cfg(not(feature = "api"))]
    println!("Rust.iq library ready; enable the `api` feature to start HTTP service at {address}");
    Ok(())
}

