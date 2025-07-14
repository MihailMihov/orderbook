use types::{
    Level, LevelView, Price,
    book::{DepthSnapshot, DepthUpdate},
};

pub trait OrderBook: Clone {
    fn from_snapshot(snapshot: DepthSnapshot) -> Self;
    fn apply_update(&mut self, update: DepthUpdate);
    fn get_bid_level(&self, price: Price) -> Option<&impl LevelView>;
    fn get_ask_level(&self, price: Price) -> Option<&impl LevelView>;
    fn best_bid(&self) -> Option<&impl LevelView>;
    fn best_ask(&self) -> Option<&impl LevelView>;
    fn bids_len(&self) -> usize;
    fn asks_len(&self) -> usize;
}

pub trait OrderBookSide: Sized {
    fn new() -> Self;
    fn from_levels(levels: Vec<Level>) -> Self;
    fn update_level(&mut self, level: Level);
    fn get_level(&self, price: Price) -> Option<&impl LevelView>;
    fn best(&self) -> Option<&impl LevelView>;
    fn len(&self) -> usize;
}

#[derive(Debug, Clone)]
pub struct DefaultOrderBook<Bids: OrderBookSide, Asks: OrderBookSide> {
    pub bids: Bids,
    pub asks: Asks,
}

impl<Bids: OrderBookSide, Asks: OrderBookSide> DefaultOrderBook<Bids, Asks> {
    pub fn new() -> Self {
        Self {
            bids: Bids::new(),
            asks: Asks::new(),
        }
    }

    pub fn from_snapshot(snapshot: DepthSnapshot) -> Self {
        DefaultOrderBook {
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

    pub fn get_bid_level(&self, price: Price) -> Option<&impl LevelView> {
        self.bids.get_level(price)
    }

    pub fn best_bid(&self) -> Option<&impl LevelView> {
        self.bids.best()
    }

    pub fn get_ask_level(&self, price: Price) -> Option<&impl LevelView> {
        self.asks.get_level(price)
    }

    pub fn best_ask(&self) -> Option<&impl LevelView> {
        self.asks.best()
    }

    pub fn bids_len(&self) -> usize {
        self.bids.len()
    }

    pub fn asks_len(&self) -> usize {
        self.asks.len()
    }
}

impl<Bids, Asks> OrderBook for DefaultOrderBook<Bids, Asks>
where
    Bids: OrderBookSide + Clone,
    Asks: OrderBookSide + Clone,
{
    fn from_snapshot(snapshot: DepthSnapshot) -> Self {
        DefaultOrderBook::from_snapshot(snapshot)
    }

    fn apply_update(&mut self, update: DepthUpdate) {
        self.apply_update(update);
    }

    fn best_bid(&self) -> Option<&impl LevelView> {
        self.best_bid()
    }

    fn best_ask(&self) -> Option<&impl LevelView> {
        self.best_ask()
    }

    fn get_bid_level(&self, price: Price) -> Option<&impl LevelView> {
        self.get_bid_level(price)
    }

    fn get_ask_level(&self, price: Price) -> Option<&impl LevelView> {
        self.get_ask_level(price)
    }

    fn bids_len(&self) -> usize {
        self.bids_len()
    }

    fn asks_len(&self) -> usize {
        self.asks_len()
    }
}
