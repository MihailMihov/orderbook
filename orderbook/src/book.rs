use types::{
    Level, Price,
    book::{DepthSnapshot, DepthUpdate},
};

pub trait OrderBookSide: Sized {
    fn new() -> Self;
    fn from_levels(levels: Vec<Level>) -> Self;
    fn update_level(&mut self, level: Level);
    fn get_level(&self, price: &Price) -> Option<&Level>;
    fn best(&self) -> Option<&Level>;
    fn len(&self) -> usize;
}

#[derive(Debug, Clone)]
pub struct OrderBook<Bids: OrderBookSide, Asks: OrderBookSide> {
    pub bids: Bids,
    pub asks: Asks,
}

impl<Bids: OrderBookSide, Asks: OrderBookSide> OrderBook<Bids, Asks> {
    pub fn new() -> Self {
        Self {
            bids: Bids::new(),
            asks: Asks::new(),
        }
    }

    pub fn from_snapshot(snapshot: DepthSnapshot) -> Self {
        OrderBook {
            bids: Bids::from_levels(snapshot.bids),
            asks: Asks::from_levels(snapshot.asks),
        }
    }

    pub fn apply_update(&mut self, update: DepthUpdate) {
        for bid in update.bids {
            self.bids.update_level(bid);
        }
        for ask in update.asks {
            self.asks.update_level(ask);
        }
    }

    pub fn get_bid_level(&self, price: &Price) -> Option<&Level> {
        self.bids.get_level(price)
    }

    pub fn best_bid(&self) -> Option<&Level> {
        self.bids.best()
    }

    pub fn get_ask_level(&self, price: &Price) -> Option<&Level> {
        self.asks.get_level(price)
    }

    pub fn best_ask(&self) -> Option<&Level> {
        self.asks.best()
    }
}
