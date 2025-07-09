pub mod binance;
pub mod book;

use std::borrow::Borrow;

use rust_decimal::Decimal;
use serde::Deserialize;

pub type Price = Decimal;
pub type Quantity = Decimal;

#[derive(PartialEq, Eq, PartialOrd, Ord, Deserialize, Debug, Clone)]
pub struct Level {
    pub price: Price,
    pub quantity: Quantity,
}

impl Borrow<Price> for Level {
    fn borrow(&self) -> &Price {
        &self.price
    }
}
