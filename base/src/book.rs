use rust_decimal::Decimal;
use std::collections::BTreeMap;
use types::{
    Order,
    book::{DepthSnapshot, DepthUpdate},
};

pub trait OrderBookSide: Sized {
    fn new() -> Self;
    fn from_orders(orders: &[Order]) -> Self;
    fn update_level(&mut self, order: &Order) -> Self;
    fn best(&self) -> Option<Order>;
    fn len(&self) -> usize;
}

#[derive(Default, Debug)]
pub struct OrderBook {
    pub bids: BTreeMap<Decimal, Decimal>,
    pub asks: BTreeMap<Decimal, Decimal>,
}

fn update_level(levels: &mut BTreeMap<Decimal, Decimal>, order: &Order) {
    let price = order.0;
    let quantity = order.1;

    if quantity.is_zero() {
        levels.remove(&price);
    } else {
        levels.insert(price, quantity);
    }
}

impl OrderBook {
    pub fn from_snapshot(snapshot: DepthSnapshot) -> Self {
        OrderBook {
            bids: snapshot.bids.iter().map(|o| (o.0, o.1)).collect(),
            asks: snapshot.asks.iter().map(|o| (o.0, o.1)).collect(),
        }
    }

    pub fn apply_update(&mut self, update: DepthUpdate) {
        for bid in &update.bids {
            update_level(&mut self.bids, &bid);
        }
        for ask in &update.asks {
            update_level(&mut self.asks, &ask);
        }
    }

    pub fn best_bid(&self) -> Option<(&Decimal, &Decimal)> {
        self.bids.iter().next_back()
    }

    pub fn best_ask(&self) -> Option<(&Decimal, &Decimal)> {
        self.asks.iter().next()
    }
}
