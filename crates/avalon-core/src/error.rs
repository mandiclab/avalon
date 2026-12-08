use std::{io, path::PathBuf};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error at {path}: {source}")]
    Io { path: PathBuf, source: io::Error },

    #[error("could not parse {path}: {message}")]
    Parse { path: PathBuf, message: String },

    #[error("no source named `{0}` is registered")]
    UnknownSource(String),

    #[error("invalid game id `{0}`")]
    InvalidGameId(String),

    #[error("could not launch {id}: {message}")]
    Launch { id: String, message: String },
}

impl Error {
    pub fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    pub fn parse(path: impl Into<PathBuf>, message: impl ToString) -> Self {
        Self::Parse {
            path: path.into(),
            message: message.to_string(),
        }
    }
}
