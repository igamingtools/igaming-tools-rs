//! The client: one read-only GET per method, cursor-paginated lists.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::error::{Error, Result};
use crate::params::{Params, DIRECTORY_PARAMS, NEWS_PARAMS, SLOT_PARAMS};
use crate::transport::{RawResponse, Transport, UreqTransport};

/// The public API root.
pub const API_BASE: &str = "https://i-gaming.tools/api/v1";
const USER_AGENT: &str = concat!("igaming-tools-rs/", env!("CARGO_PKG_VERSION"));

/// One page of a list answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// The records on this page, as the API returns them.
    pub results: Vec<Value>,
    /// Pass to [`Params::cursor`] with the same filters for the next page;
    /// `None` on the last page.
    pub next_cursor: Option<String>,
}

/// A blocking client for the iGaming Tools REST API.
///
/// Every request carries `Authorization: Token <key>`.
pub struct Client {
    api_key: String,
    base_url: String,
    transport: Box<dyn Transport>,
}

impl std::fmt::Debug for Client {
    // The key is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// A client for the public API with the given key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into().trim().to_string(),
            base_url: API_BASE.to_string(),
            transport: Box::new(UreqTransport::new()),
        }
    }

    /// Points the client at another API root, such as a staging server.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Replaces the HTTP layer, for tests or a custom agent.
    pub fn with_transport(mut self, transport: impl Transport + 'static) -> Self {
        self.transport = Box::new(transport);
        self
    }

    /// Searches online slot games by name, studio, default RTP range,
    /// volatility, mechanic, bonus buy and release date.
    ///
    /// Parameters: `search`, `provider`, `game_category`, `volatility`,
    /// `mechanic`, `has_bonus_buy`, `rtp_min`, `rtp_max`, `released_after`,
    /// `released_before`, `ordering`, `page_size`, `cursor`.
    pub fn search_slots(&self, params: &Params) -> Result<Page> {
        self.list_page("/slots/", &params.only(SLOT_PARAMS))
    }

    /// One slot's record: RTP versions, volatility, max win, bet limits,
    /// bonus buy options and their cost, features and themes.
    ///
    /// The API wraps the record in an envelope with screenshots and a raw spec
    /// sheet; this returns the record (`data`) itself.
    pub fn get_slot(&self, slug: &str) -> Result<Value> {
        let record = self.get(&["slots", &slug_of(slug)?], &[])?;
        Ok(match record {
            Value::Object(mut map) if map.contains_key("data") => {
                map.remove("data").unwrap_or(Value::Null)
            }
            other => other,
        })
    }

    /// Lists slot game studios. Parameters: `search`, `country`, `page_size`, `cursor`.
    pub fn list_providers(&self, params: &Params) -> Result<Page> {
        self.list_page("/providers/", &params.only(DIRECTORY_PARAMS))
    }

    /// One studio's profile: headquarters and offices, licences, public
    /// company contacts, and counts of slots, news articles and jobs.
    pub fn get_provider(&self, slug: &str) -> Result<Value> {
        self.get(&["providers", &slug_of(slug)?], &[])
    }

    /// Lists gambling regulators. Parameters: `search`, `country`, `page_size`, `cursor`.
    pub fn list_regulators(&self, params: &Params) -> Result<Page> {
        self.list_page("/regulators/", &params.only(DIRECTORY_PARAMS))
    }

    /// Industry news from studio and regulator websites, newest first.
    ///
    /// Parameters: `brand_slug`, `language`, `published_after`,
    /// `published_before`, `page_size`, `cursor`.
    pub fn list_news(&self, params: &Params) -> Result<Page> {
        self.list_page("/news/", &params.only(NEWS_PARAMS))
    }

    fn list_page(&self, path: &str, query: &[(String, String)]) -> Result<Page> {
        let segment = path.trim_matches('/');
        let page = self.get(&[segment], query)?;
        let Value::Object(mut map) = page else {
            return Err(Error::Decode(format!("unexpected list answer from {path}")));
        };
        let results = match map.remove("results") {
            Some(Value::Array(items)) => items,
            _ => return Err(Error::Decode(format!("unexpected list answer from {path}"))),
        };
        let next_cursor = cursor_from_next(map.get("next"));
        Ok(Page {
            results,
            next_cursor,
        })
    }

    fn get(&self, segments: &[&str], query: &[(String, String)]) -> Result<Value> {
        if self.api_key.is_empty() {
            return Err(Error::MissingApiKey);
        }
        let url = self.url(segments, query)?;
        let auth = format!("Token {}", self.api_key);
        let headers = [
            ("Authorization", auth.as_str()),
            ("Accept", "application/json"),
            ("User-Agent", USER_AGENT),
        ];
        let response = self.transport.get(url.as_str(), &headers).map_err(Error::Http)?;
        decode(response)
    }

    fn url(&self, segments: &[&str], query: &[(String, String)]) -> Result<Url> {
        let mut url = Url::parse(&self.base_url)
            .map_err(|e| Error::Http(format!("invalid base URL: {e}")))?;
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| Error::Http("invalid base URL: cannot hold a path".into()))?;
            path.pop_if_empty().extend(segments).push("");
        }
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        Ok(url)
    }
}

/// Turns a raw answer into JSON, or into [`Error::Api`] for statuses of 400 and above.
pub(crate) fn decode(response: RawResponse) -> Result<Value> {
    if response.status >= 400 {
        return Err(Error::Api {
            status: response.status,
            detail: detail(&response),
        });
    }
    serde_json::from_str(&response.body)
        .map_err(|_| Error::Decode("the answer is not JSON".into()))
}

/// DRF errors carry `detail`; field errors come as `{field: [messages]}`.
fn detail(response: &RawResponse) -> String {
    let body: Value = match serde_json::from_str(&response.body) {
        Ok(v) => v,
        Err(_) if response.reason.is_empty() => return "error".into(),
        Err(_) => return response.reason.clone(),
    };
    match body {
        Value::Object(map) => {
            if let Some(d) = map.get("detail") {
                return text(d);
            }
            map.iter()
                .map(|(k, v)| match v {
                    Value::Array(items) => {
                        let joined: Vec<String> = items.iter().map(text).collect();
                        format!("{k}: {}", joined.join(" "))
                    }
                    other => format!("{k}: {}", text(other)),
                })
                .collect::<Vec<_>>()
                .join("; ")
        }
        other => text(&other).chars().take(300).collect(),
    }
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Reads the `cursor` parameter from a page's `next` URL.
pub(crate) fn cursor_from_next(next: Option<&Value>) -> Option<String> {
    let next = match next {
        Some(Value::String(s)) if !s.is_empty() => s,
        _ => return None,
    };
    let url = Url::parse(next)
        .or_else(|_| Url::parse("http://localhost/").and_then(|base| base.join(next)))
        .ok()?;
    let cursor = url
        .query_pairs()
        .find(|(k, _)| k == "cursor")
        .map(|(_, v)| v.into_owned());
    cursor.filter(|c| !c.is_empty())
}

/// Trims whitespace and surrounding slashes, then rejects empty slugs and
/// slugs with `/` or `.` left in them.
pub(crate) fn slug_of(slug: &str) -> Result<String> {
    let clean = slug.trim().trim_matches('/');
    if clean.is_empty() || clean.contains('/') || clean.contains('.') {
        return Err(Error::InvalidSlug(slug.to_string()));
    }
    Ok(clean.to_string())
}
