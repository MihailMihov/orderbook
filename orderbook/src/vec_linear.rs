use crate::book::{DefaultOrderBook, OrderBookSide};
use std::{borrow::Borrow, cmp::Ordering};
use types::{Level, Price};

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

impl Ord for BidLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.price.cmp(&other.0.price)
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

impl Ord for AskLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.price.cmp(&other.0.price).reverse()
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
    levels: Vec<L>,
}

impl<L> OrderBookSide for Storage<L>
where
    L: Ord + From<Level> + Borrow<Level>,
{
    fn new() -> Self {
        Self { levels: Vec::new() }
    }

    fn from_levels(levels: Vec<Level>) -> Self {
        let mut levels = levels.into_iter().map(|l| L::from(l)).collect::<Vec<L>>();
        levels.sort_unstable();

        Self { levels }
    }

    fn update_level(&mut self, level: Level) {
        let sided_level = L::from(level.clone());

        let idx = self
            .levels
            .iter()
            .enumerate()
            .rev()
            .find(|&(_, l)| l <= &sided_level);

        match idx {
            Some((pos, l)) => {
                if l.borrow().price == level.price {
                    if level.quantity.is_zero() {
                        self.levels.remove(pos);
                    } else {
                        self.levels[pos] = level.into();
                    }
                }
            }
            None => {
                if !level.quantity.is_zero() {
                    self.levels.insert(0, level.into());
                }
            }
        }
    }

    fn get_level(&self, price: &Price) -> Option<&Level> {
        self.levels
            .iter()
            .rev()
            .take_while(|l| (*l).borrow().price >= *price)
            .find(|l| (*l).borrow().price == *price)
            .map(|l| l.borrow())
    }

    fn len(&self) -> usize {
        self.levels.len()
    }

    fn best(&self) -> Option<&Level> {
        self.levels.last().map(|l| l.borrow())
    }
}

type Bids = Storage<BidLevel>;
type Asks = Storage<AskLevel>;
pub type VecLinearBook = DefaultOrderBook<Bids, Asks>;
