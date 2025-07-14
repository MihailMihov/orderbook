pub mod binance;
pub mod book;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

pub type Price = Decimal;
pub type Quantity = Decimal;

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct Level {
    pub price: Price,
    pub quantity: Quantity,
}

pub trait LevelView {
    fn get_price(&self) -> Price;
    fn get_quantity(&self) -> Quantity;
}

impl LevelView for Level {
    fn get_price(&self) -> Price {
        self.price
    }

    fn get_quantity(&self) -> Quantity {
        self.quantity
    }
}
