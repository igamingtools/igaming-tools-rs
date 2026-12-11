//! Query parameters for the list and search calls.

use std::collections::BTreeMap;

/// Query parameters for a list or search call.
///
/// Empty values are dropped, booleans are sent as `"true"` / `"false"`.
/// Each call sends only the parameters it documents; other names are ignored.
///
/// ```
/// use igaming_tools::Params;
///
/// let params = Params::new()
///     .set("provider", "pragmatic-play")
///     .set("rtp_min", 96)
///     .flag("has_bonus_buy", true)
///     .page_size(20);
/// assert_eq!(params.get("has_bonus_buy"), Some("true"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Params(BTreeMap<String, String>);

impl Params {
    /// No parameters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `name` to `value`. An empty value removes the parameter.
    pub fn set(mut self, name: &str, value: impl ToString) -> Self {
        let value = value.to_string();
        if value.is_empty() {
            self.0.remove(name);
        } else {
            self.0.insert(name.to_string(), value);
        }
        self
    }

    /// Sets `name` when `value` is `Some`, removes it when `None`.
    pub fn set_opt<T: ToString>(self, name: &str, value: Option<T>) -> Self {
        match value {
            Some(v) => self.set(name, v),
            None => self.remove(name),
        }
    }

    /// Sets a boolean filter as `"true"` or `"false"`.
    pub fn flag(self, name: &str, value: bool) -> Self {
        self.set(name, if value { "true" } else { "false" })
    }

    /// Continues a list from a previous page's `next_cursor`.
    /// Repeat the same filters on later pages.
    pub fn cursor(self, cursor: &str) -> Self {
        self.set("cursor", cursor)
    }

    /// Number of results per page, 1 to 100.
    pub fn page_size(self, size: u32) -> Self {
        self.set("page_size", size)
    }

    /// Removes a parameter.
    pub fn remove(mut self, name: &str) -> Self {
        self.0.remove(name);
        self
    }

    /// The value of a parameter, if set.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    /// All parameters in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Only the named parameters, in name order.
    pub(crate) fn only(&self, names: &[&str]) -> Vec<(String, String)> {
        self.0
            .iter()
            .filter(|(k, _)| names.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

impl<K: AsRef<str>> From<BTreeMap<K, String>> for Params {
    fn from(map: BTreeMap<K, String>) -> Self {
        map.into_iter()
            .fold(Params::new(), |p, (k, v)| p.set(k.as_ref(), v))
    }
}

/// Parameters `search_slots` sends.
pub(crate) const SLOT_PARAMS: &[&str] = &[
    "search",
    "provider",
    "game_category",
    "volatility",
    "mechanic",
    "has_bonus_buy",
    "rtp_min",
    "rtp_max",
    "released_after",
    "released_before",
    "ordering",
    "page_size",
    "cursor",
];

/// Parameters `list_providers` and `list_regulators` send.
pub(crate) const DIRECTORY_PARAMS: &[&str] = &["search", "country", "page_size", "cursor"];

/// Parameters `list_news` sends.
pub(crate) const NEWS_PARAMS: &[&str] = &[
    "brand_slug",
    "language",
    "published_after",
    "published_before",
    "page_size",
    "cursor",
];
