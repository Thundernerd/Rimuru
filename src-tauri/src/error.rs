use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the forum's security check has not been passed yet")]
    SecurityCheck,

    #[error("the forum window is not open")]
    NoForumWindow,

    #[error("the forum answered with HTTP {0}")]
    Status(u16),

    #[error("Steam is rate limiting requests; try again in a minute")]
    SteamRateLimited,

    #[error("Steam: {0}")]
    Steam(String),

    #[error("{0}")]
    ForumMessage(String),

    #[error(transparent)]
    Http(#[from] reqwest::Error),

    #[error(transparent)]
    Tauri(#[from] tauri::Error),

    #[error(transparent)]
    Url(#[from] url::ParseError),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Extract(#[from] crate::extract::ExtractError),

    #[error(transparent)]
    Shortcut(#[from] crate::steam_shortcuts::ShortcutError),

    #[error(transparent)]
    Download(#[from] crate::download::DownloadError),

    #[error(transparent)]
    JDownloader(#[from] crate::jdownloader::JdError),

    #[error("{0}")]
    Opener(String),
}

impl Error {
    fn kind(&self) -> &'static str {
        match self {
            Error::SecurityCheck => "security_check",
            Error::NoForumWindow => "no_forum_window",
            Error::Status(_) => "status",
            Error::SteamRateLimited => "steam_rate_limited",
            Error::Steam(_) => "steam",
            Error::ForumMessage(_) => "forum_message",
            Error::Http(_) => "http",
            Error::Tauri(_) => "tauri",
            Error::Url(_) => "url",
            Error::Io(_) => "io",
            Error::Extract(e) => e.kind(),
            Error::Shortcut(e) => e.kind(),
            Error::Download(e) => e.kind(),
            Error::JDownloader(e) => e.kind(),
            Error::Opener(_) => "opener",
        }
    }

    /// Expected states (not signed in, cancelled, rate limited) are warnings; the rest are errors.
    fn log_level(&self) -> log::Level {
        match self.kind() {
            "security_check" | "no_forum_window" | "steam_rate_limited" | "cancelled" => {
                log::Level::Warn
            }
            _ => log::Level::Error,
        }
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        // The logging point for every error that crosses the IPC boundary.
        log::log!(self.log_level(), "{}: {}", self.kind(), self);
        let mut s = serializer.serialize_struct("Error", 2)?;
        s.serialize_field("kind", self.kind())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_states_log_as_warnings_and_failures_as_errors() {
        assert_eq!(Error::SecurityCheck.log_level(), log::Level::Warn);
        assert_eq!(Error::SteamRateLimited.log_level(), log::Level::Warn);
        assert_eq!(Error::Status(500).log_level(), log::Level::Error);
        assert_eq!(Error::Opener("x".into()).log_level(), log::Level::Error);
    }
}
