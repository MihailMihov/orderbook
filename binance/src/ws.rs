use crate::error::{Error, Result};

use types::binance::BinanceDepthUpdate;

use futures_util::{Stream, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

pub async fn depth_ws(symbol: String) -> Result<impl Stream<Item = Result<BinanceDepthUpdate>>> {
    tracing::info!("Creating WebSocket connection.");
    let url = format!(
        "wss://stream.binance.com:9443/ws/{}@depth@100ms",
        symbol.to_lowercase()
    );
    let (ws, _) = connect_async(&url).await?;
    let (_, read_stream) = ws.split();

    let parsed = read_stream
        .filter_map(|msg| async move {
            match msg {
                Ok(Message::Text(txt)) => Some(txt),
                _ => None,
            }
        })
        .map(|txt| serde_json::from_str::<BinanceDepthUpdate>(&txt).map_err(Error::from));

    Ok(parsed)
}
