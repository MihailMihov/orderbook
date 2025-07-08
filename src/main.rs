use orderbook::binance;
use orderbook::error::AppError;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let symbol = "btcusdt";

    binance::connect(symbol).await?;

    Ok(())
}
