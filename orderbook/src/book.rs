use std::marker::PhantomData;

use types::{
    Level, Price,
    book::{DepthSnapshot, DepthUpdate},
};

pub trait OrderBookSide {
    fn new() -> Self;
    fn from_levels(levels: Vec<Level>) -> Self;
    fn update_level(&mut self, level: Level);
    fn get_level(&self, price: &Price) -> Option<&Level>;
    fn best(&self) -> Option<&Level>;
    fn len(&self) -> usize;
}

pub trait LevelStorage: Sized {
    fn new() -> Self;
    fn from_levels(levels: Vec<Level>) -> Self;
    fn update_level(&mut self, level: Level);
    fn get_level(&self, price: &Price) -> Option<&Level>;
    fn len(&self) -> usize;
}

pub trait Side<S: LevelStorage> {
    fn best(storage: &S) -> Option<&Level>;
}

#[derive(Debug)]
pub struct GenericSide<Storage, SideLogic> {
    storage: Storage,
    _side: PhantomData<SideLogic>,
}

impl<Storage, SideLogic> OrderBookSide for GenericSide<Storage, SideLogic>
where
    Storage: LevelStorage,
    SideLogic: Side<Storage>,
{
    fn new() -> Self {
        Self {
            storage: Storage::new(),
            _side: PhantomData,
        }
    }

    fn from_levels(levels: Vec<Level>) -> Self {
        Self {
            storage: Storage::from_levels(levels),
            _side: PhantomData,
        }
    }

    fn update_level(&mut self, level: Level) {
        self.storage.update_level(level);
    }

    fn get_level(&self, price: &Price) -> Option<&Level> {
        self.storage.get_level(price)
    }

    fn best(&self) -> Option<&Level> {
        SideLogic::best(&self.storage)
    }

    fn len(&self) -> usize {
        self.storage.len()
    }
}

#[derive(Debug)]
pub struct OrderBook<B: OrderBookSide, A: OrderBookSide> {
    pub bids: B,
    pub asks: A,
}

impl<B: OrderBookSide, A: OrderBookSide> OrderBook<B, A> {
    pub fn new() -> Self {
        Self {
            bids: B::new(),
            asks: A::new(),
        }
    }

    pub fn from_snapshot(snapshot: DepthSnapshot) -> Self {
        OrderBook {
            bids: B::from_levels(snapshot.bids),
            asks: A::from_levels(snapshot.asks),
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
