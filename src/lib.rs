//! # current-bitcoin-price
//!
//! Fetch the current Bitcoin price from multiple exchange APIs.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! # async fn example() -> current_bitcoin_price::Result<()> {
//! // One-liner: get BTC price in USD from CoinGecko (default)
//! let price = current_bitcoin_price::fetch_current_price(None).await?;
//! println!("BTC: ${price}");
//!
//! // Pick a specific provider
//! use current_bitcoin_price::PriceProviders;
//! let price = current_bitcoin_price::fetch_current_price(
//!     Some(PriceProviders::Binance),
//! ).await?;
//! println!("BTC (Binance): ${price}");
//! # Ok(())
//! # }
//! ```
//!
//! ## Custom Provider Usage
//!
//! ```rust,no_run
//! use current_bitcoin_price::{create_provider, PriceProviders, PriceProvider, Fiat};
//!
//! # async fn example() -> current_bitcoin_price::Result<()> {
//! let provider = create_provider(PriceProviders::Kraken);
//! let price = provider.get_current_price(Fiat::Eur).await?;
//! println!("BTC in EUR (Kraken): €{price}");
//! println!("Trend: {}", provider.trend());
//! # Ok(())
//! # }
//! ```

mod error;
mod provider;
mod providers;
mod types;

pub use error::{PriceError, Result};
pub use provider::PriceProvider;
pub use providers::{
    create_provider, BinanceProvider, CoinBaseProvider, CoinDeskProvider,
    CoinGeckoProvider, KrakenProvider, PriceProviders,
};
pub use types::{Fiat, Trend};

/// Fetch the current Bitcoin price in USD.
///
/// Uses the given provider, or defaults to CoinGecko if `None`.
pub async fn fetch_current_price(
    provider: Option<PriceProviders>,
) -> Result<f64> {
    let p = create_provider(provider.unwrap_or(PriceProviders::CoinGecko));
    p.get_current_price(Fiat::Usd).await
}

#[cfg(feature = "blocking")]
pub mod blocking {
    //! Blocking (synchronous) API.
    //!
    //! Requires the `blocking` cargo feature:
    //! ```toml
    //! [dependencies]
    //! current-bitcoin-price = { version = "0.1", features = ["blocking"] }
    //! ```
    //!
    //! ## Example
    //!
    //! ```rust,no_run
    //! let price = current_bitcoin_price::blocking::fetch_current_price(None).unwrap();
    //! println!("BTC: ${price}");
    //! ```

    use crate::{PriceProviders, Result};

    /// Blocking version of [`crate::fetch_current_price`].
    pub fn fetch_current_price(
        provider: Option<PriceProviders>,
    ) -> Result<f64> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| {
                crate::PriceError::InvalidResponse(format!(
                    "failed to create tokio runtime: {e}"
                ))
            })?;
        rt.block_on(crate::fetch_current_price(provider))
    }
}
