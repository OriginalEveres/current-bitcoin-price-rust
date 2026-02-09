use std::collections::HashMap;
use std::sync::Mutex;

use reqwest::header::{HeaderMap, ACCEPT};

use crate::error::{PriceError, Result};
use crate::provider::{compute_trend, query_api, PriceProvider};
use crate::types::{Fiat, Trend};

/// CoinGecko price provider.
///
/// Uses the free CoinGecko API v3. No API key required for public endpoints.
/// API docs: <https://www.coingecko.com/en/api/documentation>
pub struct CoinGeckoProvider {
    client: reqwest::Client,
    base_url: String,
    state: Mutex<ProviderState>,
}

struct ProviderState {
    price: f64,
    trend: Trend,
}

impl CoinGeckoProvider {
    const BASE_URL: &'static str = "https://api.coingecko.com/api/v3";

    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: Self::BASE_URL.to_string(),
            state: Mutex::new(ProviderState {
                price: 0.0,
                trend: Trend::default(),
            }),
        }
    }

    /// Create a provider pointing at a custom base URL (useful for testing).
    pub fn with_base_url(base_url: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.to_string(),
            state: Mutex::new(ProviderState {
                price: 0.0,
                trend: Trend::default(),
            }),
        }
    }

    fn request_headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, "application/json".parse().unwrap());
        headers
    }
}

impl Default for CoinGeckoProvider {
    fn default() -> Self {
        Self::new()
    }
}

// Response shape: {"bitcoin": {"usd": 12345}}
type ApiResponse = HashMap<String, HashMap<String, f64>>;

#[async_trait::async_trait]
impl PriceProvider for CoinGeckoProvider {
    async fn get_current_price(&self, fiat: Fiat) -> Result<f64> {
        let url = format!(
            "{}/simple/price?ids=bitcoin&vs_currencies={}",
            self.base_url,
            fiat.as_str()
        );

        let data: ApiResponse =
            query_api(&self.client, &url, Self::request_headers()).await?;

        let price = data
            .get("bitcoin")
            .and_then(|m| m.get(fiat.as_str()))
            .copied()
            .ok_or_else(|| {
                PriceError::InvalidResponse("price not found in response".into())
            })?;

        let mut state = self.state.lock().unwrap();
        state.trend = compute_trend(state.price, price);
        state.price = price;

        Ok(price)
    }

    fn supported_fiat(&self) -> &[Fiat] {
        &[Fiat::Usd, Fiat::Eur]
    }

    fn price(&self) -> f64 {
        self.state.lock().unwrap().price
    }

    fn trend(&self) -> Trend {
        self.state.lock().unwrap().trend
    }

    fn name(&self) -> &str {
        "coingecko"
    }
}
