use futures_util::StreamExt;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};

use crate::book::OrderBook;
use crate::model::{DepthSnapshot, DepthUpdate};

async fn get_snapshot(symbol: &str) -> Result<DepthSnapshot, reqwest::Error> {
    let url = format!(
        "https://api.binance.com/api/v3/depth?symbol={}&limit=5000",
        symbol.to_uppercase()
    );

    reqwest::get(&url).await?.json::<DepthSnapshot>().await
}

pub async fn connect_to_binance(symbol: &str) -> Result<(), Box<dyn std::error::Error>> {
    let symbol_lower = symbol.to_lowercase();
    let order_book = Arc::new(Mutex::new(None::<OrderBook>));

    let (tx, mut rx) = mpsc::channel::<DepthUpdate>(100_000);

    tokio::spawn(async move {
        let url = format!("wss://stream.binance.com:9443/ws/{}@depth", symbol_lower);
        let (ws_stream, _) = connect_async(&url).await.expect("Failed to connect");
        let (_, read) = ws_stream.split();

        read.for_each_concurrent(None, |message| {
            let tx = tx.clone();
            async move {
                if let Ok(Message::Text(text)) = message {
                    if let Ok(update) = serde_json::from_str::<DepthUpdate>(&text) {
                        if tx.send(update).await.is_err() {
                            eprintln!("Receiver dropper, stopping...");
                            return;
                        }
                    }
                }
            }
        })
        .await;
    });

    println!("Starting to buffer WebSocket events...");
    let mut buffer: Vec<DepthUpdate> = Vec::new();
    if let Some(first_message) = rx.recv().await {
        buffer.push(first_message);
    } else {
        panic!("Channel closed before receiving any messages.");
    }

    'snapshot_loop: loop {
        let snapshot = get_snapshot(symbol).await?;
        println!(
            "Snapshot received with lastUpdateId: {}",
            snapshot.last_update_id
        );

        if snapshot.last_update_id < buffer[0].first_update_id {
            println!("Snapshot is too old, refetching...");
            continue 'snapshot_loop;
        }

        while let Some(msg) = rx.recv().await {
            if msg.last_update_id > snapshot.last_update_id {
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
            println!("Sync successful. Initializing order book.");

            let mut book = OrderBook::from_snapshot(&snapshot);

            for update in &buffer[index..] {
                book.apply_update(update);
            }

            *order_book.lock().unwrap() = Some(book);
            break 'snapshot_loop;
        } else {
            println!("Could not find a connecting event in the buffer. Restarting sync process...");
            buffer.clear();
            if let Some(first_message) = rx.recv().await {
                buffer.push(first_message);
            }
        }
    }

    println!("Order book synced. Processing live events...");
    while let Some(update) = rx.recv().await {
        let mut locked_book_opt = order_book.lock().unwrap();
        if let Some(book) = locked_book_opt.as_mut() {
            if update.first_update_id > book.last_update_id + 1 {
                panic!(
                    "Gap detected in WebSocket stream! U = {}, book.last_update_id = {}. Exiting.",
                    update.first_update_id, book.last_update_id
                );
            }

            if update.last_update_id <= book.last_update_id {
                continue;
            }

            book.apply_update(&update);

            if let (Some(best_bid), Some(best_ask)) =
                (book.bids.iter().next_back(), book.asks.iter().next())
            {
                println!(
                    "Best Bid: {} @ {}, Best Ask: {} @ {}",
                    best_bid.1, best_bid.0, best_ask.1, best_ask.0
                );
            }
        }
    }

    Ok(())
}
