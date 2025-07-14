use crate::book::{DefaultOrderBook, OrderBookSide};
use std::{borrow::Borrow, cmp::Ordering, marker::PhantomData};
use types::{Level, LevelView, Price, Quantity};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BidPrice(Price);

impl Ord for BidPrice {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for BidPrice {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<Price> for BidPrice {
    fn from(price: Price) -> Self {
        BidPrice(price)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskPrice(Price);

impl Ord for AskPrice {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0).reverse()
    }
}

impl PartialOrd for AskPrice {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<Price> for AskPrice {
    fn from(price: Price) -> Self {
        AskPrice(price)
    }
}

#[derive(Debug, Clone)]
pub struct BidLevel {
    price: BidPrice,
    quantity: Quantity,
}

impl LevelView for BidLevel {
    fn get_price(&self) -> Price {
        self.price.0
    }

    fn get_quantity(&self) -> Quantity {
        self.quantity
    }
}

impl From<Level> for BidLevel {
    fn from(level: Level) -> Self {
        Self {
            price: BidPrice(level.price),
            quantity: level.quantity,
        }
    }
}

impl Borrow<BidPrice> for BidLevel {
    fn borrow(&self) -> &BidPrice {
        &self.price
    }
}

impl Ord for BidLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.price.cmp(&other.price)
    }
}

impl PartialOrd for BidLevel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for BidLevel {
    fn eq(&self, other: &Self) -> bool {
        self.price == other.price
    }
}

impl Eq for BidLevel {}

#[derive(Debug, Clone)]
pub struct AskLevel {
    price: AskPrice,
    quantity: Quantity,
}

impl LevelView for AskLevel {
    fn get_price(&self) -> Price {
        self.price.0
    }

    fn get_quantity(&self) -> Quantity {
        self.quantity
    }
}

impl From<Level> for AskLevel {
    fn from(level: Level) -> Self {
        Self {
            price: AskPrice(level.price),
            quantity: level.quantity,
        }
    }
}

impl Borrow<AskPrice> for AskLevel {
    fn borrow(&self) -> &AskPrice {
        &self.price
    }
}

impl Ord for AskLevel {
    fn cmp(&self, other: &Self) -> Ordering {
        self.price.cmp(&other.price)
    }
}

impl PartialOrd for AskLevel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for AskLevel {
    fn eq(&self, other: &Self) -> bool {
        self.price == other.price
    }
}

impl Eq for AskLevel {}

#[derive(Debug, Clone)]
pub struct Storage<L, P> {
    levels: Vec<L>,
    _price: PhantomData<P>,
}

impl<L, P> OrderBookSide for Storage<L, P>
where
    L: Ord + Eq + From<Level> + Borrow<P> + LevelView,
    P: Ord + Eq + From<Price> + Clone,
{
    fn new() -> Self {
        Self {
            levels: Vec::new(),
            _price: PhantomData,
        }
    }

    fn from_levels(levels: Vec<Level>) -> Self {
        let mut levels = levels.into_iter().map(|l| L::from(l)).collect::<Vec<L>>();
        levels.sort_unstable();

        Self {
            levels,
            _price: PhantomData,
        }
    }

    fn update_level(&mut self, level: Level) {
        let is_cleared = level.quantity.is_zero();
        let sided_level = L::from(level);

        for i in (0..self.levels.len()).rev() {
            match self.levels[i].cmp(&sided_level) {
                Ordering::Equal => {
                    if is_cleared {
                        self.levels.remove(i);
                    } else {
                        self.levels[i] = sided_level;
                    }

                    return;
                }
                Ordering::Less => {
                    if !is_cleared {
                        self.levels.insert(i + 1, sided_level);
                    }

                    return;
                }
                Ordering::Greater => {}
            }
        }

        if !is_cleared {
            self.levels.insert(0, sided_level);
        }
    }

    fn get_level(&self, price: Price) -> Option<&impl LevelView> {
        let sided_price = P::from(price);

        self.levels
            .iter()
            .rev()
            .take_while(|l| (*l).borrow() >= &sided_price)
            .find(|l| (*l).borrow() == &sided_price)
    }

    fn len(&self) -> usize {
        self.levels.len()
    }

    fn best(&self) -> Option<&impl LevelView> {
        self.levels.last()
    }
}

type Bids = Storage<BidLevel, BidPrice>;
type Asks = Storage<AskLevel, AskPrice>;
pub type VecLinearBook = DefaultOrderBook<Bids, Asks>;
