//! Unit tests: no network, a recording transport stands in for HTTP.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::client::{cursor_from_next, decode, slug_of};
use crate::{Client, Error, Params, RawResponse, Transport};

#[derive(Clone)]
struct Fake {
    answer: Result<RawResponse, String>,
    seen: Arc<Mutex<Vec<(String, Vec<(String, String)>)>>>,
}

impl Fake {
    fn new(status: u16, body: &str) -> Self {
        Self {
            answer: Ok(RawResponse {
                status,
                reason: "Reason".into(),
                body: body.into(),
            }),
            seen: Arc::default(),
        }
    }

    fn last_url(&self) -> String {
        self.seen.lock().unwrap().last().unwrap().0.clone()
    }
}

impl Transport for Fake {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<RawResponse, String> {
        let headers = headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.seen.lock().unwrap().push((url.to_string(), headers));
        self.answer.clone()
    }
}

fn client(fake: &Fake) -> Client {
    Client::new(" test-key ").with_transport(fake.clone())
}

fn raw(status: u16, body: &str) -> RawResponse {
    RawResponse {
        status,
        reason: "Not Found".into(),
        body: body.into(),
    }
}

#[test]
fn slug_validation() {
    assert_eq!(slug_of("sweet-bonanza").unwrap(), "sweet-bonanza");
    assert_eq!(slug_of(" /sweet-bonanza/ ").unwrap(), "sweet-bonanza");
    for bad in ["", "  ", "/", ".", "..", "a/b", "../x", "a.b", "./"] {
        assert!(
            matches!(slug_of(bad), Err(Error::InvalidSlug(_))),
            "{bad:?} should be rejected"
        );
    }
}

#[test]
fn invalid_slug_makes_no_request() {
    let fake = Fake::new(200, "{}");
    assert!(matches!(
        client(&fake).get_slot("../admin"),
        Err(Error::InvalidSlug(_))
    ));
    assert!(fake.seen.lock().unwrap().is_empty());
}

#[test]
fn params_drop_empty_and_format_bools() {
    let p = Params::new()
        .set("search", "")
        .set("provider", "netent")
        .flag("has_bonus_buy", false)
        .set_opt::<u32>("rtp_min", None)
        .set("rtp_max", 97.5)
        .page_size(10)
        .cursor("");
    let pairs: Vec<_> = p.iter().collect();
    assert_eq!(
        pairs,
        vec![
            ("has_bonus_buy", "false"),
            ("page_size", "10"),
            ("provider", "netent"),
            ("rtp_max", "97.5"),
        ]
    );
    assert_eq!(Params::new().flag("x", true).get("x"), Some("true"));
    assert_eq!(Params::new().set("x", "a").set("x", "").get("x"), None);

    let mut map = BTreeMap::new();
    map.insert("country", "Malta".to_string());
    map.insert("search", String::new());
    let p = Params::from(map);
    assert_eq!(p.iter().collect::<Vec<_>>(), vec![("country", "Malta")]);
}

#[test]
fn only_documented_params_are_sent() {
    let fake = Fake::new(200, r#"{"next":null,"previous":null,"results":[]}"#);
    let p = Params::new()
        .set("country", "Malta")
        .set("rtp_min", 96)
        .set("bogus", 1);
    client(&fake).list_regulators(&p).unwrap();
    assert_eq!(
        fake.last_url(),
        "https://i-gaming.tools/api/v1/regulators/?country=Malta"
    );
}

#[test]
fn request_shape() {
    let fake = Fake::new(200, r#"{"next":null,"results":[{"slug":"a"}]}"#);
    let c = client(&fake);
    let page = c
        .search_slots(&Params::new().set("search", "big bass").flag("has_bonus_buy", true))
        .unwrap();
    assert_eq!(page.results, vec![json!({"slug": "a"})]);
    assert_eq!(page.next_cursor, None);
    let (url, headers) = fake.seen.lock().unwrap()[0].clone();
    assert_eq!(
        url,
        "https://i-gaming.tools/api/v1/slots/?has_bonus_buy=true&search=big+bass"
    );
    assert!(headers.contains(&("Authorization".into(), "Token test-key".into())));
    assert!(headers.contains(&("Accept".into(), "application/json".into())));

    for (call, path) in [
        ("providers", "/api/v1/providers/"),
        ("news", "/api/v1/news/"),
    ] {
        let p = Params::new();
        if call == "providers" {
            c.list_providers(&p).unwrap();
        } else {
            c.list_news(&p).unwrap();
        }
        assert_eq!(fake.last_url(), format!("https://i-gaming.tools{path}"));
    }
}

#[test]
fn base_url_override() {
    let fake = Fake::new(200, r#"{"name":"NetEnt"}"#);
    let c = Client::new("k")
        .with_base_url("http://127.0.0.1:8000/api/v1/")
        .with_transport(fake.clone());
    assert_eq!(c.get_provider("netent").unwrap(), json!({"name": "NetEnt"}));
    assert_eq!(fake.last_url(), "http://127.0.0.1:8000/api/v1/providers/netent/");
}

#[test]
fn get_slot_unwraps_data_envelope() {
    let fake = Fake::new(200, r#"{"data":{"name":"Sweet Bonanza"},"screenshots":[]}"#);
    assert_eq!(
        client(&fake).get_slot("sweet-bonanza").unwrap(),
        json!({"name": "Sweet Bonanza"})
    );
    assert_eq!(fake.last_url(), "https://i-gaming.tools/api/v1/slots/sweet-bonanza/");

    let flat = Fake::new(200, r#"{"name":"Flat"}"#);
    assert_eq!(client(&flat).get_slot("flat").unwrap(), json!({"name": "Flat"}));
}

#[test]
fn cursor_parsing() {
    let next = json!("https://i-gaming.tools/api/v1/slots/?cursor=cD0yMDI0&page_size=5");
    assert_eq!(cursor_from_next(Some(&next)).as_deref(), Some("cD0yMDI0"));
    let encoded = json!("https://x/api/v1/news/?page_size=5&cursor=cj0xJnA9MjAyNC0wMS0wMSsxMCUzQTAw");
    assert_eq!(
        cursor_from_next(Some(&encoded)).as_deref(),
        Some("cj0xJnA9MjAyNC0wMS0wMSsxMCUzQTAw")
    );
    let pct = json!("https://x/?cursor=a%3Db");
    assert_eq!(cursor_from_next(Some(&pct)).as_deref(), Some("a=b"));
    let relative = json!("/api/v1/slots/?cursor=abc");
    assert_eq!(cursor_from_next(Some(&relative)).as_deref(), Some("abc"));
    assert_eq!(cursor_from_next(Some(&json!("https://x/?page=2"))), None);
    assert_eq!(cursor_from_next(Some(&json!(null))), None);
    assert_eq!(cursor_from_next(Some(&json!(""))), None);
    assert_eq!(cursor_from_next(None), None);

    let fake = Fake::new(
        200,
        r#"{"next":"https://i-gaming.tools/api/v1/providers/?cursor=xyz","previous":null,"results":[]}"#,
    );
    let page = client(&fake).list_providers(&Params::new()).unwrap();
    assert_eq!(page.next_cursor.as_deref(), Some("xyz"));
}

#[test]
fn error_mapping() {
    assert_eq!(
        decode(raw(401, r#"{"detail":"Invalid token."}"#)),
        Err(Error::Api {
            status: 401,
            detail: "Invalid token.".into()
        })
    );
    assert_eq!(
        decode(raw(400, r#"{"rtp_min":["Enter a number."],"page_size":"Too big."}"#)),
        Err(Error::Api {
            status: 400,
            detail: "page_size: Too big.; rtp_min: Enter a number.".into()
        })
    );
    assert_eq!(
        decode(raw(404, "<html>nope</html>")),
        Err(Error::Api {
            status: 404,
            detail: "Not Found".into()
        })
    );
    assert_eq!(
        decode(raw(500, r#"["boom"]"#)),
        Err(Error::Api {
            status: 500,
            detail: r#"["boom"]"#.into()
        })
    );
    assert!(matches!(decode(raw(200, "not json")), Err(Error::Decode(_))));
    assert_eq!(decode(raw(200, "[1]")), Ok(json!([1])));
}

#[test]
fn list_shape_and_transport_errors() {
    let fake = Fake::new(200, r#"{"detail":"x"}"#);
    assert!(matches!(
        client(&fake).list_news(&Params::new()),
        Err(Error::Decode(_))
    ));
    let down = Fake {
        answer: Err("Dns Failed".into()),
        seen: Arc::default(),
    };
    assert_eq!(
        client(&down).list_news(&Params::new()),
        Err(Error::Http("Dns Failed".into()))
    );
}

#[test]
fn empty_key_is_rejected_and_never_debug_printed() {
    let fake = Fake::new(200, "{}");
    let c = Client::new("  ").with_transport(fake.clone());
    assert_eq!(c.get_provider("netent"), Err(Error::MissingApiKey));
    assert!(fake.seen.lock().unwrap().is_empty());
    let secret = Client::new("very-secret-key");
    assert!(!format!("{secret:?}").contains("very-secret-key"));
}
