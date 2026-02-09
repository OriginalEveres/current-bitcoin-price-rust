use reqwest::header::HeaderMap;
use serde::de::DeserializeOwned;

use crate::error::{PriceError, Result};
use crate::types::{Fiat, Trend};

/// Trait that all Bitcoin price providers must implement.
///
/// Each provider fetches the current BTC price from a specific exchange API.
/// Providers track the last fetched price and the trend direction.
#[async_trait::async_trait]
pub trait PriceProvider: Send + Sync {
    /// Fetch the current Bitcoin price in the given fiat currency.
    async fn get_current_price(&self, fiat: Fiat) -> Result<f64>;

    /// Returns the list of fiat currencies this provider supports.
    fn supported_fiat(&self) -> &[Fiat];

    /// Returns the last fetched price (0.0 if never fetched).
    fn price(&self) -> f64;

    /// Returns the current price trend.
    fn trend(&self) -> Trend;

    /// Returns the provider name (e.g. "coingecko").
    fn name(&self) -> &str;
}

/// Compute the new trend by comparing the new price against the previous price.
pub(crate) fn compute_trend(previous: f64, new: f64) -> Trend {
    if new > previous && previous > 0.0 {
        Trend::Up
    } else if new < previous && previous > 0.0 {
        Trend::Down
    } else {
        Trend::Stable
    }
}

/// Shared HTTP helper: sends a GET request and deserializes the JSON response.
pub(crate) async fn query_api<T: DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
    headers: HeaderMap,
) -> Result<T> {
    let response = client.get(url).headers(headers).send().await?;

    if !response.status().is_success() {
        return Err(PriceError::Api {
            status: response.status().as_u16(),
            message: response.text().await.unwrap_or_default(),
        });
    }

    let body = response.json::<T>().await?;
    Ok(body)
}
