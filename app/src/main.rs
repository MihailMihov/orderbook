use base::book::OrderBook;
use binance::{self, DepthMessage};

use anyhow::Result;
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();

    let symbol = "BTCUSDT";
    let mut stream = binance::depth_stream(symbol).await?;
    let mut book = None;

    while let Some(msg) = stream.next().await.transpose()? {
        match msg {
            DepthMessage::Reset(depth_snapshot) => {
                book = Some(OrderBook::from_snapshot(&depth_snapshot));
            }
            DepthMessage::Delta(depth_update) => {
                if let Some(b) = &mut book {
                    b.apply_update(&depth_update);
                }
            }
        }
    }

    Ok(())
}
