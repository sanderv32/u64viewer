use std::fmt;
use std::net::Ipv4Addr;
use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::Serialize;

use super::keys::C64Key;

/// How an input event changes a key's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Transition {
    Press,
    Release,
    Tap,
}

/// One event of a `POST /v1/machine:input` batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InputEvent {
    Keyboard {
        transition: Transition,
        inputs: Vec<C64Key>,
    },
    ReleaseAll,
}

/// Request body of `POST /v1/machine:input`.
#[derive(Debug, Serialize)]
pub struct InputBatch<'a> {
    pub events: &'a [InputEvent],
}

#[derive(Debug)]
pub enum InputError {
    Request(reqwest::Error),
    Status(StatusCode, String),
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(e) => write!(f, "request failed: {e}"),
            Self::Status(status, body) => write!(f, "unexpected response status {status}: {body}"),
        }
    }
}

impl std::error::Error for InputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Request(e) => Some(e),
            Self::Status(..) => None,
        }
    }
}

/// Client for the input injection call of the Ultimate 64 REST API.
pub struct InputClient {
    client: Client,
    url: String,
    password: Option<String>,
}

impl InputClient {
    /// # Panics
    ///
    /// Panics if the HTTP client cannot be built (TLS backend or resolver
    /// initialisation failure).
    #[must_use]
    pub fn new(address: Ipv4Addr, password: Option<String>) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(2))
                .build()
                .expect("failed to build HTTP client"),
            url: format!("http://{address}/v1/machine:input"),
            password,
        }
    }

    /// Applies `events`, in order, on the C64.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails to send, or if the device
    /// responds with a non-success status.
    pub async fn apply(&self, events: &[InputEvent]) -> Result<(), InputError> {
        let mut request = self.client.post(&self.url).json(&InputBatch { events });
        if let Some(password) = &self.password {
            request = request.header("X-Password", password);
        }
        let response = request.send().await.map_err(InputError::Request)?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(InputError::Status(status, body));
        }
        Ok(())
    }
}
