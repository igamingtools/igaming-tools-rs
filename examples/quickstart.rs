//! Search slots, read one record, list studios and news.
//!
//! IGT_API_KEY=your-key cargo run --example quickstart

use igaming_tools::{Client, Params};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("IGT_API_KEY")?);

    let page = client.search_slots(
        &Params::new()
            .set("rtp_min", 96)
            .flag("has_bonus_buy", true)
            .set("ordering", "-release_date")
            .page_size(5),
    )?;
    for slot in &page.results {
        println!("{}  {}", slot["slug"].as_str().unwrap_or(""), slot["name"]);
    }

    if let Some(slug) = page.results.first().and_then(|s| s["slug"].as_str()) {
        let slot = client.get_slot(slug)?;
        println!("\n{}: volatility {}", slot["name"], slot["volatility"]);
    }

    if let Some(cursor) = page.next_cursor {
        println!("\nnext page cursor: {cursor}");
    }

    let studios = client.list_providers(&Params::new().set("country", "Malta").page_size(3))?;
    println!("\n{} studios on this page", studios.results.len());

    let news = client.list_news(&Params::new().set("language", "en").page_size(3))?;
    for article in &news.results {
        println!("- {}  {}", article["published_at"], article["title_en"]);
    }
    Ok(())
}
