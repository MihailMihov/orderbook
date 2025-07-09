use tokio::sync::mpsc::{self, Receiver};
use tracing::{error, info, instrument, warn};

use crate::{binance::{api::get_snapshot, stream}, book::OrderBook, model::DepthUpdate};

use super::BinanceError;

#[instrument(
    name = "binance_loop",
    skip_all,
    fields(symbol = %symbol)
)]
pub async fn binance_loop(symbol: String) -> Result<(), BinanceError> {
    let (tx, mut rx) = mpsc::channel::<DepthUpdate>(32_768);

    let symbol_lower = symbol.to_lowercase();
    tokio::spawn(async move {
        stream::handle_messages(&symbol_lower, tx).await;
    });

    let mut order_book = initialize_order_book(&symbol, &mut rx).await?;

    info!("Order book synced. Processing live events...");
    while let Some(update) = rx.recv().await {
        if order_book.last_update_id + 1 < update.first_update_id {
            error!(
                book_last_update_id = order_book.last_update_id,
                update_first_update_id = update.first_update_id,
                "Gap detected in OrderUpdate stream!"
            );

            return Err(BinanceError::StreamGapDetected);
        }

        if update.last_update_id <= order_book.last_update_id {
            continue;
        }

        order_book.apply_update(&update);

        if let (Some(best_bid), Some(best_ask)) =
            (order_book.bids.iter().next_back(), order_book.asks.iter().next())
        {
            info!(
                "Best Bid: {} @ {}, Best Ask: {} @ {}",
                best_bid.1, best_bid.0, best_ask.1, best_ask.0
            );
        }
    }

    Ok(())
}

async fn initialize_order_book(symbol: &str, rx: &mut Receiver<DepthUpdate>) -> Result<OrderBook, BinanceError> {
    info!("Buffering OrderUpdates to prepare for sync...");
    let mut buffer: Vec<DepthUpdate> = Vec::new();
    let first_message = rx.recv().await.ok_or(BinanceError::ChannelClosed)?;
    buffer.push(first_message);

    loop {
        let snapshot = get_snapshot(symbol).await?;
        info!(
            last_update_id = snapshot.last_update_id,
            "Snapshot received."
        );

        if snapshot.last_update_id < buffer[0].first_update_id {
            warn!(
                snapshot_last_update_id = snapshot.last_update_id,
                first_delta_first_update_id = buffer[0].first_update_id,
                "Snapshot is too old. Fetching again..."
            );
            continue;
        }

        while let Some(msg) = rx.recv().await {
            let msg_last_update_id = msg.last_update_id;

            buffer.push(msg);

            if snapshot.last_update_id < msg_last_update_id {
                break;
            }
        }

        let first_applicable_index = buffer.iter().position(|update| {
            update.first_update_id <= snapshot.last_update_id + 1
                && update.last_update_id >= snapshot.last_update_id + 1
        });

        if let Some(index) = first_applicable_index {
            info!(
                U = buffer[index].first_update_id,
                uprim = snapshot.last_update_id,
                u = buffer[index].last_update_id,
                "Found snapshot with u' in [U; u] of first message"
            );

            info!("Creating OrderBook...");
            let mut book = OrderBook::from_snapshot(&snapshot);

            info!(
                index = index,
                "Applying updates after first applicable update"
            );
            for update in &buffer[index..] {
                book.apply_update(update);
            }

            return Ok(book);
        } else {
            warn!("Could not find a connecting event in the buffer. Restarting sync process...");
            buffer.clear();
            if let Some(first_message) = rx.recv().await {
                buffer.push(first_message);
            }
        }
    }
}
