use serde::{Deserialize, Serialize};

use crate::Level;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BinanceDepthSnapshot {
    #[serde(rename = "lastUpdateId")]
    pub last_update_id: u64,
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BinanceDepthUpdate {
    #[serde(rename = "U")]
    pub first_update_id: u64,
    #[serde(rename = "u")]
    pub last_update_id: u64,
    #[serde(rename = "b")]
    pub bids: Vec<Level>,
    #[serde(rename = "a")]
    pub asks: Vec<Level>,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum BinanceDepthMessage {
    Reset(BinanceDepthSnapshot),
    Delta(BinanceDepthUpdate),
}
