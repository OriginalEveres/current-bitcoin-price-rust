use std::sync::Mutex;

use reqwest::header::{HeaderMap, ACCEPT};
use serde::Deserialize;

use crate::error::{PriceError, Result};
use crate::provider::{compute_trend, query_api, PriceProvider};
use crate::types::{Fiat, Trend};

/// Coinbase price provider.
///
/// Uses the Coinbase Exchange API. No API key required for public endpoints.
/// API docs: <https://docs.cloud.coinbase.com/exchange/reference>
pub struct CoinBaseProvider {
    client: reqwest::Client,
    base_url: String,
    state: Mutex<ProviderState>,
}

struct ProviderState {
    price: f64,
    trend: Trend,
}

impl CoinBaseProvider {
    const BASE_URL: &'static str = "https://api.exchange.coinbase.com";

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

    fn fiat_to_product_id(fiat: Fiat) -> &'static str {
        match fiat {
            Fiat::Usd => "BTC-USD",
            Fiat::Eur => "BTC-EUR",
        }
    }
}

impl Default for CoinBaseProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct ApiResponse {
    price: String,
}

#[async_trait::async_trait]
impl PriceProvider for CoinBaseProvider {
    async fn get_current_price(&self, fiat: Fiat) -> Result<f64> {
        let product_id = Self::fiat_to_product_id(fiat);
        let url = format!("{}/products/{}/ticker", self.base_url, product_id);

        let data: ApiResponse =
            query_api(&self.client, &url, Self::request_headers()).await?;

        let price: f64 = data.price.parse().map_err(|_| {
            PriceError::InvalidResponse(format!(
                "could not parse price: '{}'",
                data.price
            ))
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
        "coinbase"
    }
}
