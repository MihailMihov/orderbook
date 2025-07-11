use crate::api::fetch_snapshot;
use crate::error::Error;
use crate::error::Result;
use crate::ws::depth_ws;

use types::binance::BinanceDepthSnapshot;
use types::binance::BinanceDepthUpdate;

use std::collections::VecDeque;

use futures_util::Stream;
use futures_util::StreamExt;
use tokio::sync::mpsc;

pub async fn bootstrap(
    symbol: String,
) -> Result<(BinanceDepthSnapshot, mpsc::Receiver<BinanceDepthUpdate>)> {
    tracing::debug!("Creating WebSocket and waiting for first BinanceDepthUpdate.");
    let mut ws = Box::pin(depth_ws(symbol.clone()).await?);
    let mut buf = VecDeque::new();

    let first_depth_update = ws.next().await.transpose()?.ok_or(Error::WsStreamEnded)?;
    let buffer_first_update_id = first_depth_update.first_update_id;
    buf.push_back(first_depth_update);

    tracing::info!(
        buffer_first_update_id = buffer_first_update_id,
        "Received first BinanceDepthUpdate."
    );

    let mut snapshot_fut = Box::pin(fetch_snapshot(&symbol));
    loop {
        tokio::select! {
            maybe_update = ws.next() => {
                let update = maybe_update.transpose()?.ok_or(Error::WsStreamEnded)?;
                buf.push_back(update);
                tracing::debug!(buffered_events = buf.len(), "Buffered a BinanceDepthUpdate.");
            },
            snapshot_result = &mut snapshot_fut, if !buf.is_empty() => {
                match snapshot_result {
                    Ok(snapshot) => {
                        tracing::debug!(snapshot_last_update_id = snapshot.last_update_id, "Fetched a snapshot.");

                        let buffer_first_update_id = buf.front().unwrap().first_update_id;

                        if snapshot.last_update_id >= buffer_first_update_id {
                            tracing::info!("Got usable BinanceDepthSnapshot. Dropping included BinanceDepthUpdate's.");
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
                    },
                    Err(e) => {
                        tracing::warn!(error = ?e, "Snapshot request failed, retrying");
                    }
                }

                snapshot_fut = Box::pin(fetch_snapshot(&symbol));
            }
        }
    }
}

async fn forward<S>(mut stream: S, tx: mpsc::Sender<BinanceDepthUpdate>)
where
    S: Stream<Item = Result<BinanceDepthUpdate>> + Unpin,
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
