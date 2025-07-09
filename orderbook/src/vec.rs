use types::{Level, Price};

use crate::book::{GenericSide, LevelStorage, OrderBook, Side};

impl LevelStorage for Vec<Level> {
    fn new() -> Self {
        Vec::new()
    }

    fn from_levels(mut levels: Vec<Level>) -> Self {
        levels.sort_unstable_by(|a, b| a.price.cmp(&b.price));
        levels
    }

    fn update_level(&mut self, level: Level) {
        match self.binary_search_by_key(&level.price, |l| l.price) {
            Ok(index) => {
                if level.quantity.is_zero() {
                    self.remove(index);
                } else {
                    self[index].quantity = level.quantity;
                }
            }
            Err(index) => {
                if !level.quantity.is_zero() {
                    self.insert(index, level);
                }
            }
        }
    }

    fn get_level(&self, price: &Price) -> Option<&Level> {
        match self.binary_search_by_key(price, |l| l.price) {
            Ok(index) => Some(&self[index]),
            Err(_) => None,
        }
    }

    fn len(&self) -> usize {
        self.len()
    }
}

pub struct BidSide;
impl Side<Vec<Level>> for BidSide {
    fn best(storage: &Vec<Level>) -> Option<&Level> {
        storage.last()
    }
}

pub struct AskSide;
impl Side<Vec<Level>> for AskSide {
    fn best(storage: &Vec<Level>) -> Option<&Level> {
        storage.first()
    }
}

pub type VecBids = GenericSide<Vec<Level>, BidSide>;
pub type VecAsks = GenericSide<Vec<Level>, AskSide>;

pub type VecBook = OrderBook<VecBids, VecAsks>;
