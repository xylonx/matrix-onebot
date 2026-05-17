use crate::db::schema::OnebotProtocol;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("Axum extension extraction error: {0}")]
    Extension(#[from] axum::extract::rejection::ExtensionRejection),

    #[error("Query parameter extraction error: {0}")]
    Query(#[from] axum::extract::rejection::QueryRejection),

    #[error("Path parameter extraction error: {0}")]
    Path(#[from] axum::extract::rejection::PathRejection),

    #[error("Header extraction error: {0}")]
    Header(#[from] axum_extra::typed_header::TypedHeaderRejection),

    #[error("Invalid header value: {0}")]
    HeaderValue(#[from] reqwest::header::InvalidHeaderValue),

    #[error("Request body bytes extraction error: {0}")]
    Bytes(#[from] axum::extract::rejection::BytesRejection),

    #[error("Request body string extraction error: {0}")]
    String(#[from] axum::extract::rejection::StringRejection),

    #[error("Failed to convert http request to Matrix request: {0}")]
    RumaHttpRequest(#[from] ruma::api::error::FromHttpRequestError),

    #[error("Invalid json payload: {0}")]
    Json(#[from] axum::extract::rejection::JsonRejection),

    #[error("Invalid json error: {0}")]
    SerdeJson(#[from] serde_json::Error),

    #[error("Authentication failed: {0}")]
    Unauthorized(String),

    #[error("Instance {1} with protocol {0:?} does not exist")]
    InstanceNotExist(OnebotProtocol, uuid::Uuid),

    #[error("Incorrect event token for instance {0}")]
    IncorrectOnebotEventToken(uuid::Uuid),

    #[error("User does not exist: {0}")]
    UserNotExist(String),

    #[error("Room does not exist: {0}")]
    RoomNotExist(String),

    #[error("Failed to parse ruma id: {0}")]
    RumaIdParse(#[from] ruma::IdParseError),

    #[error("Failed to parse int: {0}")]
    Parse(#[from] std::num::ParseIntError),

    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),

    #[error("Http client error: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("Failed to call http request: {0}")]
    HttpRequest(String),

    #[error("Matrix client error: {0}")]
    MatrixClient(#[from] Box<matrix_sdk::ClientBuildError>),

    #[error("Matrix error: {0}")]
    Matrix(#[from] matrix_sdk::Error),

    #[error("Matrix http error: {0}")]
    MatrixHttp(#[from] matrix_sdk::HttpError),

    #[error("Expect id {0} but get {1}")]
    UnmatchedId(String, String),

    #[error("Failed to parse url: {0}")]
    UriParse(#[from] url::ParseError),

    #[error("User is not in namespace: {0}")]
    UserNotInNamespace(String),
}

pub type Result<T> = std::result::Result<T, Error>;
