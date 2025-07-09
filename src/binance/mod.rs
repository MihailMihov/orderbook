pub mod api;
pub mod error;
pub mod stream;
pub mod sync_loop;

pub use error::BinanceError;

use tokio::task::JoinHandle;
use tracing::{info, instrument};

#[instrument(
    name = "binance_connector",
    skip_all,
    fields(symbol = %symbol)
)]
pub fn connect(symbol: &str) -> JoinHandle<Result<(), BinanceError>> {
    info!(symbol = symbol, "Spawning Binance orderbook loop..");

    tokio::spawn(sync_loop::binance_loop(symbol.to_owned()))
}

