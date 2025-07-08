pub mod api;
pub mod error;
pub mod stream;

pub use error::BinanceError;

use crate::book::OrderBook;
use crate::model::DepthUpdate;

use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tracing::{error, info, instrument, warn};

use self::{api::get_snapshot, stream::handle_messages};

#[instrument(
    name = "binance_connector",
    skip_all,
    fields(symbol = %symbol)
)]
pub async fn connect(symbol: &str) -> Result<(), BinanceError> {
    let order_book = Arc::new(Mutex::new(None::<OrderBook>));
    let (tx, mut rx) = mpsc::channel::<DepthUpdate>(100_000);

    let symbol_lower = symbol.to_lowercase();
    tokio::spawn(async move {
        handle_messages(&symbol_lower, tx).await;
    });

    info!("Buffering OrderUpdates to prepare for sync...");
    let mut buffer: Vec<DepthUpdate> = Vec::new();
    let first_message = rx.recv().await.ok_or(BinanceError::ChannelClosed)?;
    buffer.push(first_message);

    'snapshot_loop: loop {
        let snapshot = get_snapshot(symbol).await?;
        info!(
            last_update_id = snapshot.last_update_id,
            "Snapshot received."
        );

        if snapshot.last_update_id < buffer[0].first_update_id {
            warn!("Snapshot is too old, refetching...");
            continue 'snapshot_loop;
        }

        while let Some(msg) = rx.recv().await {
            if snapshot.last_update_id < msg.last_update_id {
                buffer.push(msg);
                break;
            }
            buffer.push(msg);
        }

        let first_applicable_index = buffer.iter().position(|update| {
            update.first_update_id <= snapshot.last_update_id + 1
                && update.last_update_id >= snapshot.last_update_id + 1
        });

        if let Some(index) = first_applicable_index {
            info!(
                first_applicable_index = first_applicable_index,
                "Found OrderUpdate with U in [U; u] of last snapshot."
            );

            info!("Creating OrderBook...");
            let mut book = OrderBook::from_snapshot(&snapshot);

            info!("Applying updates after first applicable update");
            for update in &buffer[index..] {
                book.apply_update(update);
            }

            *order_book.lock().unwrap() = Some(book);
            break 'snapshot_loop;
        } else {
            warn!("Could not find a connecting event in the buffer. Restarting sync process...");
            buffer.clear();
            if let Some(first_message) = rx.recv().await {
                buffer.push(first_message);
            }
        }
    }

    info!("Order book synced. Processing live events...");
    while let Some(update) = rx.recv().await {
        let mut locked_book_opt = order_book.lock().unwrap();
        if let Some(book) = locked_book_opt.as_mut() {
            if update.first_update_id > book.last_update_id + 1 {
                error!(
                    update_first_update_id = update.first_update_id,
                    book_last_update_id = book.last_update_id,
                    "Gap detected in OrderUpdate stream!"
                );
            }

            if update.last_update_id <= book.last_update_id {
                continue;
            }

            book.apply_update(&update);

            if let (Some(best_bid), Some(best_ask)) =
                (book.bids.iter().next_back(), book.asks.iter().next())
            {
                info!(
                    "Best Bid: {} @ {}, Best Ask: {} @ {}",
                    best_bid.1, best_bid.0, best_ask.1, best_ask.0
                );
            }
        }
    }

    Ok(())
}
