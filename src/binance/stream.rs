use crate::model::DepthUpdate;

use futures_util::StreamExt;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};

pub async fn handle_messages(symbol_lower: &str, tx: mpsc::Sender<DepthUpdate>) {
    let url = format!("wss://stream.binance.com:9443/ws/{}@depth", symbol_lower);
    let (ws_stream, _) = connect_async(&url).await.expect("Failed to connect");
    let (_, read) = ws_stream.split();

    read.for_each_concurrent(None, |message| {
        let tx = tx.clone();
        async move {
            if let Ok(Message::Text(text)) = message {
                if let Ok(update) = serde_json::from_str::<DepthUpdate>(&text) {
                    if tx.send(update).await.is_err() {
                        // Receiver has been dropped, so we can stop.
                    }
                }
            }
        }
    })
    .await;
}
