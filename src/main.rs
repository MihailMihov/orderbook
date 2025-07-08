use std::error::Error;

use orderbook::binance::connect_to_binance;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let symbol = "btcusdt";

    connect_to_binance(symbol).await?;

    Ok(())
}
