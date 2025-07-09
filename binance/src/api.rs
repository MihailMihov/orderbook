use crate::error::Result;

use base::model::DepthSnapshot;

use reqwest;

pub async fn fetch_snapshot(symbol: &str) -> Result<DepthSnapshot> {
    tracing::info!("Fetching DepthSnapshot.");
    let url = format!(
        "https://api.binance.com/api/v3/depth?symbol={}&limit=5000",
        symbol.to_uppercase()
    );

    Ok(reqwest::get(&url).await?.json::<DepthSnapshot>().await?)
}
