use anyhow::Result;
use futures_util::StreamExt;
use std::fs::File;
use std::io::{BufWriter, Write};
use tracing::info;
use tracing_subscriber::EnvFilter;
use types::binance::BinanceDepthMessage;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let symbol = "BTCUSDT";
    let output_file = "capture.json";

    let file = File::create(output_file)?;
    let mut writer = BufWriter::new(file);

    info!("Connecting to {} depth stream...", symbol);
    let mut stream = binance::depth_stream(symbol).await?;
    info!(
        "Connection successful. Capturing data to {}...",
        output_file
    );
    info!("Press Ctrl+C to stop.");

    if let Some(Ok(BinanceDepthMessage::Reset(snapshot))) = stream.next().await {
        let msg = BinanceDepthMessage::Reset(snapshot);
        serde_json::to_writer(&mut writer, &msg)?;
    } else {
        anyhow::bail!("Failed to get initial snapshot from stream.");
    }

    for _ in 0..10 {
        if let Some(msg_result) = stream.next().await {
            let msg = msg_result?;
            if let BinanceDepthMessage::Delta(_) = &msg {
                serde_json::to_writer(&mut writer, &msg)?;
            }
        } else {
            anyhow::bail!("Failed to get update from stream.");
        }
    }

    writer.flush()?;
    info!("Flushed BufWriter.");

    Ok(())
}
