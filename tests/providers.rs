use current_bitcoin_price::{
    create_provider, CoinGeckoProvider, BinanceProvider, CoinBaseProvider,
    CoinDeskProvider, KrakenProvider, Fiat, PriceProvider, PriceProviders, Trend,
};
use mockito::{Mock, Server};

// ─── CoinGecko ───────────────────────────────────────────────────────────────

async fn mock_coingecko(server: &mut Server, body: &str, status: usize) -> Mock {
    server
        .mock("GET", "/simple/price")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("ids".into(), "bitcoin".into()),
            mockito::Matcher::UrlEncoded("vs_currencies".into(), "usd".into()),
        ]))
        .with_status(status)
        .with_header("content-type", "application/json")
        .with_body(body)
        .create_async()
        .await
}

#[tokio::test]
async fn coingecko_returns_price() {
    let mut server = Server::new_async().await;
    let _m = mock_coingecko(&mut server, r#"{"bitcoin":{"usd":42000.5}}"#, 200).await;

    let provider = CoinGeckoProvider::with_base_url(&server.url());
    let price = provider.get_current_price(Fiat::Usd).await.unwrap();

    assert_eq!(price, 42000.5);
    assert_eq!(provider.price(), 42000.5);
    assert_eq!(provider.trend(), Trend::Stable); // first fetch is always stable
    assert_eq!(provider.name(), "coingecko");
}

#[tokio::test]
async fn coingecko_trend_goes_up() {
    let mut server = Server::new_async().await;
    let provider = CoinGeckoProvider::with_base_url(&server.url());

    // First fetch at 40000
    let m1 = server
        .mock("GET", mockito::Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"bitcoin":{"usd":40000}}"#)
        .create_async()
        .await;
    provider.get_current_price(Fiat::Usd).await.unwrap();
    assert_eq!(provider.price(), 40000.0);
    m1.remove_async().await;

    // Second fetch at 42000 → trend should be Up
    let _m2 = server
        .mock("GET", mockito::Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"bitcoin":{"usd":42000}}"#)
        .create_async()
        .await;

    let price = provider.get_current_price(Fiat::Usd).await.unwrap();
    assert_eq!(price, 42000.0);
    assert_eq!(provider.trend(), Trend::Up);
}

#[tokio::test]
async fn coingecko_trend_goes_down() {
    let mut server = Server::new_async().await;
    let provider = CoinGeckoProvider::with_base_url(&server.url());

    // First fetch at 42000
    let m1 = server
        .mock("GET", mockito::Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"bitcoin":{"usd":42000}}"#)
        .create_async()
        .await;
    provider.get_current_price(Fiat::Usd).await.unwrap();
    assert_eq!(provider.price(), 42000.0);
    m1.remove_async().await;

    // Second fetch at 40000 → trend should be Down
    let _m2 = server
        .mock("GET", mockito::Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"bitcoin":{"usd":40000}}"#)
        .create_async()
        .await;

    provider.get_current_price(Fiat::Usd).await.unwrap();
    assert_eq!(provider.trend(), Trend::Down);
}

#[tokio::test]
async fn coingecko_api_error() {
    let mut server = Server::new_async().await;
    let _m = mock_coingecko(&mut server, "rate limited", 429).await;

    let provider = CoinGeckoProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn coingecko_invalid_response() {
    let mut server = Server::new_async().await;
    let _m = mock_coingecko(&mut server, r#"{"btc":{"usd":"NaN"}}"#, 200).await;

    let provider = CoinGeckoProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

// ─── Binance ─────────────────────────────────────────────────────────────────

#[tokio::test]
async fn binance_returns_price() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/v3/ticker/price")
        .match_query(mockito::Matcher::UrlEncoded(
            "symbol".into(),
            "BTCUSDT".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"symbol":"BTCUSDT","price":"43210.50"}"#)
        .create_async()
        .await;

    let provider = BinanceProvider::with_base_url(&server.url());
    let price = provider.get_current_price(Fiat::Usd).await.unwrap();

    assert_eq!(price, 43210.5);
    assert_eq!(provider.name(), "binance");
}

#[tokio::test]
async fn binance_api_error() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/v3/ticker/price")
        .with_status(500)
        .with_body("internal error")
        .create_async()
        .await;

    let provider = BinanceProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn binance_invalid_price_string() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/api/v3/ticker/price")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"symbol":"BTCUSDT","price":"not_a_number"}"#)
        .create_async()
        .await;

    let provider = BinanceProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

// ─── CoinDesk ────────────────────────────────────────────────────────────────

#[tokio::test]
async fn coindesk_returns_price() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/index/cc/v1/latest/tick")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("market".into(), "cadli".into()),
            mockito::Matcher::UrlEncoded("instruments".into(), "BTC-USD".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"Data":{"BTC-USD":{"VALUE":44000.25}},"Err":{}}"#)
        .create_async()
        .await;

    let provider = CoinDeskProvider::with_base_url(&server.url());
    let price = provider.get_current_price(Fiat::Usd).await.unwrap();

    assert_eq!(price, 44000.25);
    assert_eq!(provider.name(), "coindesk");
}

#[tokio::test]
async fn coindesk_missing_instrument() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/index/cc/v1/latest/tick")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"Data":{},"Err":{}}"#)
        .create_async()
        .await;

    let provider = CoinDeskProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

// ─── Coinbase ────────────────────────────────────────────────────────────────

#[tokio::test]
async fn coinbase_returns_price() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/products/BTC-USD/ticker")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"price":"45000.75","volume":"1234.56"}"#)
        .create_async()
        .await;

    let provider = CoinBaseProvider::with_base_url(&server.url());
    let price = provider.get_current_price(Fiat::Usd).await.unwrap();

    assert_eq!(price, 45000.75);
    assert_eq!(provider.name(), "coinbase");
}

#[tokio::test]
async fn coinbase_eur() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/products/BTC-EUR/ticker")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"price":"41000.00"}"#)
        .create_async()
        .await;

    let provider = CoinBaseProvider::with_base_url(&server.url());
    let price = provider.get_current_price(Fiat::Eur).await.unwrap();
    assert_eq!(price, 41000.0);
}

// ─── Kraken ──────────────────────────────────────────────────────────────────

#[tokio::test]
async fn kraken_returns_price() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/0/public/Ticker")
        .match_query(mockito::Matcher::UrlEncoded(
            "pair".into(),
            "XBTUSD".into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"error":[],"result":{"XXBTZUSD":{"c":["46000.10","0.001"]}}}"#,
        )
        .create_async()
        .await;

    let provider = KrakenProvider::with_base_url(&server.url());
    let price = provider.get_current_price(Fiat::Usd).await.unwrap();

    assert_eq!(price, 46000.1);
    assert_eq!(provider.name(), "kraken");
}

#[tokio::test]
async fn kraken_api_error_field() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/0/public/Ticker")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":["EGeneral:Invalid arguments"],"result":{}}"#)
        .create_async()
        .await;

    let provider = KrakenProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn kraken_empty_result() {
    let mut server = Server::new_async().await;
    let _m = server
        .mock("GET", "/0/public/Ticker")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":[],"result":{}}"#)
        .create_async()
        .await;

    let provider = KrakenProvider::with_base_url(&server.url());
    let result = provider.get_current_price(Fiat::Usd).await;
    assert!(result.is_err());
}

// ─── Factory ─────────────────────────────────────────────────────────────────

#[test]
fn factory_creates_all_providers() {
    let providers = [
        (PriceProviders::CoinGecko, "coingecko"),
        (PriceProviders::Binance, "binance"),
        (PriceProviders::CoinDesk, "coindesk"),
        (PriceProviders::CoinBase, "coinbase"),
        (PriceProviders::Kraken, "kraken"),
    ];

    for (variant, expected_name) in providers {
        let provider = create_provider(variant);
        assert_eq!(provider.name(), expected_name);
        assert_eq!(provider.price(), 0.0);
        assert_eq!(provider.trend(), Trend::Stable);
    }
}

#[test]
fn supported_fiat_includes_usd_and_eur() {
    let provider = create_provider(PriceProviders::CoinGecko);
    let fiat = provider.supported_fiat();
    assert!(fiat.contains(&Fiat::Usd));
    assert!(fiat.contains(&Fiat::Eur));
}
