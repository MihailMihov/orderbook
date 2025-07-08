use thiserror::Error;

#[derive(Debug, Error)]
pub enum BinanceError {
    #[error("HTTP request error: {0}")]
    Reqwest(#[from] reqwest::Error),
    #[error("WebSocket connection error: {0}")]
    Tungstenite(#[from] tokio_tungstenite::tungstenite::Error),
    #[error("JSON deserialization error: {0}")]
    SerdeJson(#[from] serde_json::Error),
    #[error("Synchronization error: Snapshot is older than the first received event.")]
    SnapshotTooOld,
    #[error("Synchronization error: No connecting event found in the buffer.")]
    SyncEventNotFound,
    #[error("WebSocket stream out of sync: Gap detected.")]
    StreamGapDetected,
    #[error("The message channel was unexpectedly closed.")]
    ChannelClosed,
}
