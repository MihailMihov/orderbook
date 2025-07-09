use crate::{
    Level,
    binance::{BinanceDepthSnapshot, BinanceDepthUpdate},
};

#[derive(Debug, Clone)]
pub struct DepthSnapshot {
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

impl From<BinanceDepthSnapshot> for DepthSnapshot {
    fn from(bds: BinanceDepthSnapshot) -> Self {
        DepthSnapshot {
            bids: bds.bids,
            asks: bds.asks,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DepthUpdate {
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

impl From<BinanceDepthUpdate> for DepthUpdate {
    fn from(bdu: BinanceDepthUpdate) -> Self {
        DepthUpdate {
            bids: bdu.bids,
            asks: bdu.asks,
        }
    }
}
