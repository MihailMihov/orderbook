use std::{borrow::Borrow, cmp::Ordering, collections::BTreeSet};

use types::{Level, Price};

use crate::book::{DefaultOrderBook, OrderBookSide};

#[derive(Debug, Clone)]
pub struct BidLevel(pub Level);

impl From<Level> for BidLevel {
    fn from(level: Level) -> Self {
        BidLevel(level)
    }
}

impl Borrow<Level> for BidLevel {
    fn borrow(&self) -> &Level {
        &self.0
    }
}

impl Borrow<Price> for BidLevel {
    fn borrow(&self) -> &Price {
        &self.0.price
    }
}

impl Ord for BidLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.price.cmp(&other.0.price).reverse()
    }
}

impl PartialOrd for BidLevel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for BidLevel {
    fn eq(&self, other: &Self) -> bool {
        self.0.price == other.0.price
    }
}

impl Eq for BidLevel {}

#[derive(Debug, Clone)]
pub struct AskLevel(pub Level);

impl From<Level> for AskLevel {
    fn from(level: Level) -> Self {
        AskLevel(level)
    }
}

impl Borrow<Level> for AskLevel {
    fn borrow(&self) -> &Level {
        &self.0
    }
}

impl Borrow<Price> for AskLevel {
    fn borrow(&self) -> &Price {
        &self.0.price
    }
}

impl Ord for AskLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.price.cmp(&other.0.price)
    }
}

impl PartialOrd for AskLevel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for AskLevel {
    fn eq(&self, other: &Self) -> bool {
        self.0.price == other.0.price
    }
}

impl Eq for AskLevel {}

#[derive(Debug, Clone)]
pub struct Storage<L> {
    levels: BTreeSet<L>,
}

impl<L> OrderBookSide for Storage<L>
where
    L: Ord + From<Level> + Borrow<Level> + Borrow<Price>,
{
    fn new() -> Self {
        Self {
            levels: BTreeSet::new(),
        }
    }

    fn from_levels(levels: Vec<Level>) -> Self {
        Self {
            levels: levels.into_iter().map(L::from).collect(),
        }
    }

    fn update_level(&mut self, level: Level) {
        let is_zero = level.quantity.is_zero();
        let wrapper = L::from(level);
        if is_zero {
            self.levels.remove(&wrapper);
        } else {
            self.levels.replace(wrapper);
        }
    }

    fn get_level(&self, price: &Price) -> Option<&Level> {
        self.levels.get(price).map(|l| l.borrow())
    }

    fn best(&self) -> Option<&Level> {
        self.levels.first().map(|l| l.borrow())
    }

    fn len(&self) -> usize {
        self.levels.len()
    }
}

type BidStorage = Storage<BidLevel>;
type AskStorage = Storage<AskLevel>;
pub type BTreeBook = DefaultOrderBook<BidStorage, AskStorage>;
