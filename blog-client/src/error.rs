use thiserror::Error;

#[derive(Debug, Error)]
pub enum BlogClientError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("gRPC error: {0}")]
    Grpc(#[from] tonic::Status),

    #[error("gRPC transport error: {0}")]
    Transport(#[from] tonic::transport::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Not found")]
    NotFound,

    #[error("Unauthorized: no token set")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,

    #[error("Already exists")]
    AlreadyExists,

    #[error("Request error: {0}")]
    InvalidRequest(String),

    #[error("Server error: {status} - {message}")]
    ServerError { status: u16, message: String },
}
