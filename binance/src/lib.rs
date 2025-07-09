pub mod api;
pub mod bootstrap;
pub mod error;
pub mod stream;
pub mod ws;

use base::model::{DepthSnapshot, DepthUpdate};
use error::Result;
use futures_util::Stream;
use stream::DepthStream;

#[derive(Debug)]
pub enum DepthMessage {
    Reset(DepthSnapshot),
    Delta(DepthUpdate),
}

#[tracing::instrument(skip_all, fields(symbol = %symbol))]
pub async fn depth_stream(symbol: &str) -> Result<impl Stream<Item = Result<DepthMessage>>> {
    tracing::info!("Spawning DepthStream.");
    Ok(DepthStream::spawn(symbol.to_owned()).await)
}
