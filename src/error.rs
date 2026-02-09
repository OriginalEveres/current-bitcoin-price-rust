/// Errors that can occur when fetching Bitcoin prices.
#[derive(Debug, thiserror::Error)]
pub enum PriceError {
    /// An HTTP-level error (connection failed, timeout, etc.).
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// The API returned a non-success status code.
    #[error("API error (status {status}): {message}")]
    Api { status: u16, message: String },

    /// The API response could not be parsed or was missing expected data.
    #[error("Invalid API response: {0}")]
    InvalidResponse(String),
}

/// A convenience alias for `std::result::Result<T, PriceError>`.
pub type Result<T> = std::result::Result<T, PriceError>;
