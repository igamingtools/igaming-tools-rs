//! A blocking client for the [iGaming Tools](https://i-gaming.tools/) REST API.
//!
//! iGaming Tools publishes data about the online slot vertical: slot specs
//! captured from each game's live demo and checked with OCR, studios with
//! licence numbers, regulators and industry news. It is a data publisher,
//! not a casino.
//!
//! ```no_run
//! use igaming_tools::{Client, Params};
//!
//! let client = Client::new(std::env::var("IGT_API_KEY")?);
//! let page = client.search_slots(&Params::new().set("search", "gates of olympus"))?;
//! for slot in &page.results {
//!     println!("{} ({})", slot["name"], slot["slug"]);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! List calls are cursor-paginated: pass [`Page::next_cursor`] to
//! [`Params::cursor`] with the same filters to read the next page.
//! API reference: <https://i-gaming.tools/docs/>.

mod client;
mod error;
mod params;
mod transport;

pub use client::{Client, Page, API_BASE};
pub use error::{Error, Result};
pub use params::Params;
pub use transport::{RawResponse, Transport, UreqTransport};

#[cfg(test)]
mod tests;
