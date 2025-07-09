pub mod binance;
pub mod book;

use rust_decimal::Decimal;
use serde::Deserialize;

pub type Price = Decimal;
pub type Quantity = Decimal;

#[derive(Deserialize, Debug, Clone)]
pub struct Order(pub Price, pub Quantity);
