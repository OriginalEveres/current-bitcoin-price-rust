use std::sync::Mutex;

use reqwest::header::{HeaderMap, ACCEPT};
use serde::Deserialize;

use crate::error::{PriceError, Result};
use crate::provider::{compute_trend, query_api, PriceProvider};
use crate::types::{Fiat, Trend};

/// Binance price provider.
///
/// Uses the public Binance API. No API key required.
/// API docs: <https://binance-docs.github.io/apidocs/>
pub struct BinanceProvider {
    client: reqwest::Client,
    base_url: String,
    state: Mutex<ProviderState>,
}

struct ProviderState {
    price: f64,
    trend: Trend,
}

impl BinanceProvider {
    const BASE_URL: &'static str = "https://api.binance.com";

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

    fn fiat_to_symbol_suffix(fiat: Fiat) -> &'static str {
        match fiat {
            Fiat::Usd => "USDT",
            Fiat::Eur => "EUR",
        }
    }
}

impl Default for BinanceProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct ApiResponse {
    price: String,
}

#[async_trait::async_trait]
impl PriceProvider for BinanceProvider {
    async fn get_current_price(&self, fiat: Fiat) -> Result<f64> {
        let suffix = Self::fiat_to_symbol_suffix(fiat);
        let url = format!(
            "{}/api/v3/ticker/price?symbol=BTC{}",
            self.base_url, suffix
        );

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
        "binance"
    }
}
