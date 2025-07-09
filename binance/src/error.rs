use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("HTTP request error: {0}")]
    Reqwest(#[from] reqwest::Error),
    #[error("WebSocket connection error: {0}")]
    WsError(#[from] tokio_tungstenite::tungstenite::Error),
    #[error("WebSocket stream ended.")]
    WsStreamEnded,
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

pub type Result<T, E = Error> = std::result::Result<T, E>;
