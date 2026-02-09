use std::collections::HashMap;
use std::sync::Mutex;

use reqwest::header::{HeaderMap, ACCEPT};
use serde::Deserialize;

use crate::error::{PriceError, Result};
use crate::provider::{compute_trend, query_api, PriceProvider};
use crate::types::{Fiat, Trend};

/// CoinDesk price provider.
///
/// Uses the CoinDesk Data API.
/// API docs: <https://data.coindesk.com/docs>
pub struct CoinDeskProvider {
    client: reqwest::Client,
    base_url: String,
    state: Mutex<ProviderState>,
}

struct ProviderState {
    price: f64,
    trend: Trend,
}

impl CoinDeskProvider {
    const BASE_URL: &'static str = "https://data-api.coindesk.com";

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

impl Default for CoinDeskProvider {
    fn default() -> Self {
        Self::new()
    }
}

// Response shape: {"Data": {"BTC-USD": {"VALUE": 12345.0, ...}}, "Err": {}}
#[derive(Deserialize)]
struct ApiResponse {
    #[serde(rename = "Data")]
    data: HashMap<String, InstrumentData>,
}

#[derive(Deserialize)]
struct InstrumentData {
    #[serde(rename = "VALUE")]
    value: Option<f64>,
}

#[async_trait::async_trait]
impl PriceProvider for CoinDeskProvider {
    async fn get_current_price(&self, fiat: Fiat) -> Result<f64> {
        let instrument = format!("BTC-{}", fiat.as_upper());
        let url = format!(
            "{}/index/cc/v1/latest/tick?market=cadli&instruments={}",
            self.base_url, instrument
        );

        let data: ApiResponse =
            query_api(&self.client, &url, Self::request_headers()).await?;

        let price = data
            .data
            .get(&instrument)
            .and_then(|d| d.value)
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
        "coindesk"
    }
}
