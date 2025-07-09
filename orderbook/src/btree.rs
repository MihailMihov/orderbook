use std::collections::BTreeSet;

use types::{Level, Price};

use crate::book::{GenericSide, LevelStorage, OrderBook, Side};

impl LevelStorage for BTreeSet<Level> {
    fn new() -> Self {
        BTreeSet::new()
    }

    fn from_levels(levels: Vec<Level>) -> Self {
        BTreeSet::from_iter(levels)
    }

    fn update_level(&mut self, level: Level) {
        if level.quantity.is_zero() {
            self.remove(&level.price);
        } else {
            self.replace(level);
        }
    }

    fn get_level(&self, price: &Price) -> Option<&Level> {
        self.get(price)
    }

    fn len(&self) -> usize {
        self.len()
    }
}

pub struct BidSide;
impl Side<BTreeSet<Level>> for BidSide {
    fn best(storage: &BTreeSet<Level>) -> Option<&Level> {
        storage.last()
    }
}

pub struct AskSide;
impl Side<BTreeSet<Level>> for AskSide {
    fn best(storage: &BTreeSet<Level>) -> Option<&Level> {
        storage.first()
    }
}

pub type BTreeBids = GenericSide<BTreeSet<Level>, BidSide>;
pub type BTreeAsks = GenericSide<BTreeSet<Level>, AskSide>;

pub type BTreeBook = OrderBook<BTreeBids, BTreeAsks>;
