use thiserror::Error;

use crate::binance::BinanceError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Binance error: {0}")]
    BinanceError(#[from] BinanceError),
}
