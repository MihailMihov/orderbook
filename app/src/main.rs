use anyhow::Result;
use futures_util::StreamExt;
use orderbook::btree::BTreeBook;
use tracing_subscriber::EnvFilter;
use types::binance::BinanceDepthMessage;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let symbol = "BTCUSDT";
    let mut stream = binance::depth_stream(symbol).await?;
    let mut book = None;

    while let Some(msg) = stream.next().await.transpose()? {
        match msg {
            BinanceDepthMessage::Reset(depth_snapshot) => {
                book = Some(BTreeBook::from_snapshot(depth_snapshot.into()));
            }
            BinanceDepthMessage::Delta(depth_update) => {
                if let Some(b) = &mut book {
                    b.apply_update(depth_update.into());
                }
            }
        }
    }

    Ok(())
}
