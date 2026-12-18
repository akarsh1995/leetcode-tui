use thiserror::Error;

#[derive(Error, Debug)]
pub enum LcAppError {
    #[error("Your LeetCode session has expired. Press 'L' in the TUI or run `leetui login` to sign in again.")]
    CookiesExpiredError,

    #[error("Deserialization/serialization failed: {0}")]
    DeserializeError(#[from] serde_json::Error),

    #[error("LeetCode API error: {0}")]
    ApiError(String),

    #[error("Network request error.")]
    RequestError(#[from] reqwest::Error),

    #[error("Status {code:?}: {contents:?}")]
    StatusCodeError { code: String, contents: String },

    #[error("Error while building reqwest client: {0}")]
    ClientBuildError(#[from] reqwest::header::InvalidHeaderValue),

    #[error("Language does not exist for question {0}")]
    LanguageDoesNotExistError(String),
}

pub type AppResult<T> = Result<T, LcAppError>;
