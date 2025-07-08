use crate::model::{DepthSnapshot, DepthUpdate, Order};
use rust_decimal::Decimal;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct OrderBook {
    pub last_update_id: u64,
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
    pub fn from_snapshot(snapshot: &DepthSnapshot) -> Self {
        OrderBook {
            last_update_id: snapshot.last_update_id,
            bids: snapshot.bids.iter().map(|o| (o.0, o.1)).collect(),
            asks: snapshot.asks.iter().map(|o| (o.0, o.1)).collect(),
        }
    }

    pub fn apply_update(&mut self, update: &DepthUpdate) {
        for bid in &update.bids {
            update_level(&mut self.bids, &bid);
        }
        for ask in &update.asks {
            update_level(&mut self.asks, &ask);
        }

        self.last_update_id = update.last_update_id;
    }

    pub fn best_bid(&self) -> Option<(&Decimal, &Decimal)> {
        self.bids.iter().next_back()
    }

    pub fn best_ask(&self) -> Option<(&Decimal, &Decimal)> {
        self.asks.iter().next()
    }
}
