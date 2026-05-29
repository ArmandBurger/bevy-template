//! Single error type for every fallible persistence operation. Wraps
//! the two underlying error sources — `rusqlite` and `serde_json` — so
//! domain methods can chain `?` without manual `map_err` calls.

#[derive(Debug)]
pub enum PersistenceError {
    Database(rusqlite::Error),
    Serialization(serde_json::Error),
}

impl std::fmt::Display for PersistenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(inner) => write!(formatter, "database error: {inner}"),
            Self::Serialization(inner) => write!(formatter, "serialization error: {inner}"),
        }
    }
}

impl std::error::Error for PersistenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(inner) => Some(inner),
            Self::Serialization(inner) => Some(inner),
        }
    }
}

impl From<rusqlite::Error> for PersistenceError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}

impl From<serde_json::Error> for PersistenceError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error)
    }
}

pub type PersistenceResult<OutputType> = Result<OutputType, PersistenceError>;
