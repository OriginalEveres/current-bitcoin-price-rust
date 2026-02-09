use std::collections::HashMap;
use std::sync::Mutex;

use reqwest::header::{HeaderMap, ACCEPT};
use serde::Deserialize;

use crate::error::{PriceError, Result};
use crate::provider::{compute_trend, query_api, PriceProvider};
use crate::types::{Fiat, Trend};

/// Kraken price provider.
///
/// Uses the public Kraken REST API. No API key required.
/// API docs: <https://docs.kraken.com/rest/>
pub struct KrakenProvider {
    client: reqwest::Client,
    base_url: String,
    state: Mutex<ProviderState>,
}

struct ProviderState {
    price: f64,
    trend: Trend,
}

impl KrakenProvider {
    const BASE_URL: &'static str = "https://api.kraken.com";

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

    fn fiat_to_pair(fiat: Fiat) -> &'static str {
        match fiat {
            Fiat::Usd => "XBTUSD",
            Fiat::Eur => "XBTEUR",
        }
    }
}

impl Default for KrakenProvider {
    fn default() -> Self {
        Self::new()
    }
}

// Kraken response: {"error":[],"result":{"XXBTZUSD":{"c":["12345.0","0.001"],...}}}
// The "c" field contains [price, lot_volume] for the last trade.
#[derive(Deserialize)]
struct ApiResponse {
    error: Vec<String>,
    result: HashMap<String, TickerData>,
}

#[derive(Deserialize)]
struct TickerData {
    /// Last trade closed: [price, lot_volume]
    c: Vec<String>,
}

#[async_trait::async_trait]
impl PriceProvider for KrakenProvider {
    async fn get_current_price(&self, fiat: Fiat) -> Result<f64> {
        let pair = Self::fiat_to_pair(fiat);
        let url = format!("{}/0/public/Ticker?pair={}", self.base_url, pair);

        let data: ApiResponse =
            query_api(&self.client, &url, Self::request_headers()).await?;

        if !data.error.is_empty() {
            return Err(PriceError::Api {
                status: 0,
                message: data.error.join(", "),
            });
        }

        // Kraken returns results keyed by their internal pair name (e.g. "XXBTZUSD")
        let ticker = data
            .result
            .values()
            .next()
            .ok_or_else(|| {
                PriceError::InvalidResponse("no ticker data in response".into())
            })?;

        let price_str = ticker.c.first().ok_or_else(|| {
            PriceError::InvalidResponse("no price in ticker data".into())
        })?;

        let price: f64 = price_str.parse().map_err(|_| {
            PriceError::InvalidResponse(format!(
                "could not parse price: '{}'",
                price_str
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
        "kraken"
    }
}
