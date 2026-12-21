use std::{io, path::Path};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{path}: {source}")]
    Io { path: String, source: io::Error },

    #[error("{path}: {message}")]
    Parse { path: String, message: String },

    #[error("not an avalon addon (no addon.json): {0}")]
    NotAnAddon(String),

    #[error("an addon with the id \"{0}\" is already installed")]
    AlreadyInstalled(String),

    #[error("\"{0}\" comes with avalon: it can only be switched off")]
    BuiltIn(String),

    #[error("no addon with the id \"{0}\"")]
    Unknown(String),

    #[error("the addon \"{addon}\" has no setting \"{setting}\" that takes this value")]
    InvalidSetting { addon: String, setting: String },

    #[error("invalid addon id \"{0}\": use lowercase letters, digits and dashes")]
    InvalidId(String),
}

impl Error {
    pub(crate) fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.display().to_string(),
            source,
        }
    }

    pub(crate) fn parse(path: &Path, message: impl ToString) -> Self {
        Self::Parse {
            path: path.display().to_string(),
            message: message.to_string(),
        }
    }
}
