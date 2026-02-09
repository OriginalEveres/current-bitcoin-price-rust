mod binance;
mod coinbase;
mod coindesk;
mod coingecko;
mod kraken;

pub use binance::BinanceProvider;
pub use coinbase::CoinBaseProvider;
pub use coindesk::CoinDeskProvider;
pub use coingecko::CoinGeckoProvider;
pub use kraken::KrakenProvider;

use crate::provider::PriceProvider;

/// Available price provider backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PriceProviders {
    CoinGecko,
    Binance,
    CoinDesk,
    CoinBase,
    Kraken,
}

/// Create a boxed [`PriceProvider`] for the given backend.
pub fn create_provider(provider: PriceProviders) -> Box<dyn PriceProvider> {
    match provider {
        PriceProviders::CoinGecko => Box::new(CoinGeckoProvider::new()),
        PriceProviders::Binance => Box::new(BinanceProvider::new()),
        PriceProviders::CoinDesk => Box::new(CoinDeskProvider::new()),
        PriceProviders::CoinBase => Box::new(CoinBaseProvider::new()),
        PriceProviders::Kraken => Box::new(KrakenProvider::new()),
    }
}
