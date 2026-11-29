//! Checked numeric tooltip metadata supplies a search hint, never complete item content.

use super::{SearchError, TOOLTIP_CALLBACK, WEBSITE};
use scraper::Selector;
use serde::Deserialize;

/// Keeps only the fields needed to check numeric identity and the displayed name.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Metadata {
    /// Must explicitly identify the magic-item resource.
    #[serde(rename = "Type")]
    kind: String,
    /// Must equal the requested positive numeric ID.
    id: u64,
    /// Must identify the fixed tooltip route and callback.
    url: String,
    /// Used only to extract the one displayed title.
    tooltip: String,
}

/// Parses the fixed JSONP envelope without executing its callback or returning its body.
pub(super) fn name(bytes: &[u8], id: &str) -> Result<String, SearchError> {
    let invalid = || SearchError::InvalidResponse;
    let body = std::str::from_utf8(bytes).map_err(|_| invalid())?.trim();
    let body = body.strip_suffix(';').unwrap_or(body).trim_end();
    let json = body
        .strip_prefix(TOOLTIP_CALLBACK)
        .and_then(|body| body.strip_prefix('('))
        .and_then(|body| body.strip_suffix(')'))
        .ok_or_else(invalid)?;
    let metadata: Metadata = serde_json::from_str(json).map_err(|_| invalid())?;
    let url = reqwest::Url::parse(&metadata.url).map_err(|_| invalid())?;
    if metadata.kind != "magic-item"
        || metadata.id.to_string() != id
        || url.origin().ascii_serialization() != WEBSITE
        || !url.username().is_empty()
        || url.password().is_some()
        || !super::query::tooltip_url(&url)
        || url.path() != format!("/magic-items/{id}/tooltip")
    {
        return Err(invalid());
    }
    if metadata.tooltip.len() > super::MAX_RESULT_BYTES {
        return Err(SearchError::LimitExceeded);
    }
    let document = super::detail_document::tooltip(&metadata.tooltip)?;
    if !document.errors.is_empty() {
        return Err(invalid());
    }
    let root = Selector::parse(".tooltip.tooltip-magic-item").map_err(|_| invalid())?;
    let mut roots = document.select(&root);
    let root = roots.next().ok_or_else(invalid)?;
    if roots.next().is_some() {
        return Err(invalid());
    }
    let title_selector = Selector::parse(".tooltip-header-title").map_err(|_| invalid())?;
    if document.select(&title_selector).count() != 1 {
        return Err(invalid());
    }
    let title = root.select(&title_selector).next().ok_or_else(invalid)?;
    crate::record_html::page::validate_fragment(&title.html()).map_err(|error| {
        if matches!(error, crate::record_html::HtmlError::LimitExceeded) {
            SearchError::LimitExceeded
        } else {
            SearchError::InvalidResponse
        }
    })?;
    let name = title
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if name.len() > 256 || !crate::public_config::valid_text(&name) {
        return Err(invalid());
    }
    Ok(name)
}
