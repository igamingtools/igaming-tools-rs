# igaming-tools

A blocking Rust client for the [iGaming Tools](https://i-gaming.tools/) REST API.

iGaming Tools collects data on online slots: each game's live demo is loaded in a headless
browser and its specs are verified with OCR. The API also covers game studios and their
licence numbers, gambling regulators, and industry news. The service publishes data; it is
not a casino. This crate is read-only and returns the API's JSON as `serde_json::Value`.

## Install

```sh
cargo add igaming-tools
```

or in `Cargo.toml`:

```toml
[dependencies]
igaming-tools = "0.1"
```

The crate uses `ureq` with rustls and needs no async runtime.

## Quick start

Get a free API key: sign up at <https://i-gaming.tools/>, confirm your email, then create a
key on <https://i-gaming.tools/account/>.

```rust
use igaming_tools::{Client, Params};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("IGT_API_KEY")?);

    let filters = Params::new()
        .set("provider", "pragmatic-play")
        .set("rtp_min", 96)
        .flag("has_bonus_buy", true)
        .page_size(10);
    let page = client.search_slots(&filters)?;
    for slot in &page.results {
        println!("{} {}", slot["slug"], slot["name"]);
    }

    // Cursor pagination: repeat the same filters with the cursor.
    if let Some(cursor) = &page.next_cursor {
        let next = client.search_slots(&filters.clone().cursor(cursor))?;
        println!("{} more", next.results.len());
    }

    if let Some(slug) = page.results.first().and_then(|s| s["slug"].as_str()) {
        let slot = client.get_slot(slug)?;
        println!("{}: RTP {} / variants {}", slot["name"], slot["rtp_default"], slot["rtp_variants"]);
    }
    Ok(())
}
```

Run the bundled example with `IGT_API_KEY=... cargo run --example quickstart`.

## Methods

| Method | Endpoint | Parameters |
|---|---|---|
| `search_slots(&Params)` | `GET /slots/` | `search`, `provider`, `game_category`, `volatility`, `mechanic`, `has_bonus_buy`, `rtp_min`, `rtp_max`, `released_after`, `released_before`, `ordering`, `page_size`, `cursor` |
| `get_slot(slug)` | `GET /slots/{slug}/` | one slot record: RTP versions, volatility, max win, bet limits, bonus buy options, features, themes |
| `list_providers(&Params)` | `GET /providers/` | `search`, `country`, `page_size`, `cursor` |
| `get_provider(slug)` | `GET /providers/{slug}/` | one studio: offices, licences, public contacts, counts |
| `list_regulators(&Params)` | `GET /regulators/` | `search`, `country`, `page_size`, `cursor` |
| `list_news(&Params)` | `GET /news/` | `brand_slug`, `language`, `published_after`, `published_before`, `page_size`, `cursor` |

List methods return `Page { results: Vec<Value>, next_cursor: Option<String> }`.
`Params` drops empty values and sends booleans as `true` / `false`; each method sends only
the parameters listed for it.

Errors are `igaming_tools::Error`: `Api { status, detail }` for HTTP 4xx/5xx answers
(with the API's `detail` message), `Http` when the request did not complete, `Decode` for an
unexpected answer, `InvalidSlug` for a slug that is empty or contains `/` or `.`, and
`MissingApiKey`.

`Client::with_base_url` points the client at another API root; `Client::with_transport`
swaps the HTTP layer, for tests.

## Links

- Homepage: <https://i-gaming.tools/>
- API documentation: <https://i-gaming.tools/docs/>
- Repository: <https://github.com/igamingtools/igaming-tools-rs>

## License

MIT
