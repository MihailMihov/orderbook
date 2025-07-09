use crate::api::fetch_snapshot;
use crate::error::Error;
use crate::error::Result;
use crate::ws::depth_ws;

use std::collections::VecDeque;

use futures_util::Stream;
use futures_util::StreamExt;
use tokio::sync::mpsc;

use base::model::DepthSnapshot;
use base::model::DepthUpdate;

pub async fn bootstrap(symbol: String) -> Result<(DepthSnapshot, mpsc::Receiver<DepthUpdate>)> {
    tracing::debug!("Creating WebSocket and waiting for first DepthUpdate.");
    let mut ws = Box::pin(depth_ws(symbol.clone()).await?);
    let mut buf = VecDeque::new();

    let first_depth_update = ws.next().await.transpose()?.ok_or(Error::WsStreamEnded)?;
    let buffer_first_update_id = first_depth_update.first_update_id;
    buf.push_back(first_depth_update);

    tracing::info!(
        buffer_first_update_id = buffer_first_update_id,
        "Received first DepthUpdate."
    );

    loop {
        tokio::select! {
            maybe_update = ws.next() => {
                let update = maybe_update.transpose()?.ok_or(Error::WsStreamEnded)?;
                buf.push_back(update);
                tracing::debug!(buffered_events = buf.len(), "Buffered a DepthUpdate.");
            },
            Ok(snapshot) = fetch_snapshot(&symbol), if !buf.is_empty() => {
                tracing::debug!(snapshot_last_update_id = snapshot.last_update_id, "Fetched a snapshot.");

                let buffer_first_update_id = buf.front().unwrap().first_update_id;

                if snapshot.last_update_id >= buffer_first_update_id {
                    tracing::info!("Got usable DepthSnapshot. Dropping included DepthUpdate's.");
                    while buf.front().map_or(false, |e| e.last_update_id <= snapshot.last_update_id) {
                        buf.pop_front();
                    }

                    let (tx, rx) = mpsc::channel(1024);
                    tracing::debug!("Draining {} updates and forwarding live events.", buf.len());
                    for e in buf.drain(..) {
                        tx.send(e).await.ok();
                    }

                    tokio::spawn(forward(ws, tx));
                    return Ok((snapshot, rx));

                } else {
                    tracing::debug!(
                        snapshot_last_update_id = snapshot.last_update_id,
                        buffer_first_update_id = buffer_first_update_id,
                        "Snapshot is too old. Discarding."
                    );
                }
            }
        }
    }
}

async fn forward<S>(mut stream: S, tx: mpsc::Sender<DepthUpdate>)
where
    S: Stream<Item = Result<DepthUpdate>> + Unpin,
{
    while let Some(item_result) = stream.next().await {
        if let Ok(item) = item_result {
            if tx.send(item).await.is_err() {
                tracing::warn!("Receiver was dropped.");
                break;
            }
        }
    }
}
