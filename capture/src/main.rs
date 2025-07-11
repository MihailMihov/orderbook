use binance::DepthMessage;
use anyhow::Result;
use futures_util::StreamExt;
use std::fs::File;
use std::io::BufWriter;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let symbol = "BTCUSDT";
    let output_file = "capture.bin";
    
    let file = File::create(output_file)?;
    let mut writer = BufWriter::new(file);

    let config = bincode::config::standard();

    info!("Connecting to {} depth stream...", symbol);
    let mut stream = binance::depth_stream(symbol).await?;
    info!("Connection successful. Capturing data to {}...", output_file);
    info!("Press Ctrl+C to stop.");

    if let Some(Ok(DepthMessage::Reset(snapshot))) = stream.next().await {
        let msg = DepthMessage::Reset(snapshot);
        bincode::serde::encode_into_std_write(&msg, &mut writer, config)?;
    } else {
        anyhow::bail!("Failed to get initial snapshot from stream.");
    }
    
    while let Some(msg_result) = stream.next().await {
        let msg = msg_result?;
        if let DepthMessage::Delta(_) = &msg {
            bincode::serde::encode_into_std_write(&msg, &mut writer, config)?;
        }
    }

    Ok(())
}
