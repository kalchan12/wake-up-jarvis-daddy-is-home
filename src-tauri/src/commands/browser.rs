use serde::{Deserialize, Serialize};
use std::process::Command;

/// Browser-related actions that can be performed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BrowserAction {
    OpenUrl(String),
    Search(String),
    OpenNewTab,
}

#[derive(Debug, thiserror::Error)]
pub enum BrowserError {
    #[error("Failed to execute browser action: {0}")]
    ActionFailed(String),
}

/// Open a URL in the default browser.
/// TODO: Support specifying a particular browser from settings.
pub fn open_url(url: &str) -> Result<(), BrowserError> {
    log::info!("Opening URL: {}", url);
    Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map_err(|e| BrowserError::ActionFailed(e.to_string()))?;
    Ok(())
}

/// Perform a web search using the default browser.
/// TODO: Make search engine configurable (Google, DuckDuckGo, etc.).
pub fn search(query: &str) -> Result<(), BrowserError> {
    let encoded: String = query.split_whitespace().collect::<Vec<_>>().join("+");
    let url = format!("https://www.google.com/search?q={}", encoded);
    open_url(&url)
}
