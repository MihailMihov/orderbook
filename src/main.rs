use orderbook::binance;
use orderbook::error::AppError;
use tracing_subscriber::{EnvFilter, FmtSubscriber};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let subscriber = FmtSubscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let symbol = "BTCUSDT";
    tracing::info!("Starting application for symbol: {}", symbol);

    if let Err(e) = binance::connect(symbol).await {
        tracing::error!("binance::connect error: {}", e);
    }

    Ok(())
}
