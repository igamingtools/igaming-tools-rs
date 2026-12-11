//! Live calls against the public API. Ignored by default; run with
//! `IGT_API_KEY=... cargo test -- --ignored`.

use igaming_tools::{Client, Params};
use serde_json::Value;

fn client() -> Client {
    let key = std::env::var("IGT_API_KEY").expect("set IGT_API_KEY to run the live tests");
    Client::new(key)
}

fn first_slug(results: &[Value]) -> String {
    results
        .first()
        .and_then(|r| r["slug"].as_str())
        .expect("a record with a slug")
        .to_string()
}

#[test]
#[ignore]
fn live_slots() {
    let c = client();
    let page = c
        .search_slots(&Params::new().set("ordering", "-release_date").page_size(2))
        .unwrap();
    assert!(!page.results.is_empty());
    let slot = c.get_slot(&first_slug(&page.results)).unwrap();
    assert!(slot["name"].is_string(), "slot record has a name");
    if let Some(cursor) = page.next_cursor {
        let next = c
            .search_slots(&Params::new().set("ordering", "-release_date").page_size(2).cursor(&cursor))
            .unwrap();
        assert!(!next.results.is_empty());
    }
}

#[test]
#[ignore]
fn live_providers() {
    let c = client();
    let page = c.list_providers(&Params::new().page_size(1)).unwrap();
    assert_eq!(page.results.len(), 1);
    let studio = c.get_provider(&first_slug(&page.results)).unwrap();
    assert!(studio["name"].is_string(), "studio record has a name");
}

#[test]
#[ignore]
fn live_regulators() {
    let page = client()
        .list_regulators(&Params::new().set("search", "malta").page_size(5))
        .unwrap();
    assert!(!page.results.is_empty());
}

#[test]
#[ignore]
fn live_news() {
    let page = client()
        .list_news(&Params::new().set("language", "en").page_size(3))
        .unwrap();
    assert!(!page.results.is_empty());
}

#[test]
#[ignore]
fn live_bad_key_is_api_error() {
    let err = Client::new("not-a-real-key")
        .list_regulators(&Params::new())
        .unwrap_err();
    assert!(
        matches!(err, igaming_tools::Error::Api { status: 401 | 403, .. }),
        "got {err:?}"
    );
}
