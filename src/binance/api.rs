use crate::model::DepthSnapshot;

use reqwest;

pub async fn get_snapshot(symbol: &str) -> Result<DepthSnapshot, reqwest::Error> {
    let url = format!(
        "https://api.binance.com/api/v3/depth?symbol={}&limit=5000",
        symbol.to_uppercase()
    );

    reqwest::get(&url).await?.json::<DepthSnapshot>().await
}
