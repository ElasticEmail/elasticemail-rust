//! Load Statistics
//!
//! Loads account-wide email statistics for November 2026.
//!
//! Required Access Level: ViewReports
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example loadStatistics

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{statistics_api, Error};

#[tokio::main]
async fn main() {
    let Ok(api_key) = std::env::var("ELASTICEMAIL_API_KEY") else {
        eprintln!("Set ELASTICEMAIL_API_KEY to your Elastic Email API key.");
        std::process::exit(1);
    };

    let config = Configuration {
        api_key: Some(ApiKey {
            prefix: None,
            key: api_key,
        }),
        ..Default::default() // base_path defaults to https://api.elasticemail.com/v4
    };

    let from = "2026-11-01T00:00:00".to_string();
    let to = Some("2026-11-30T00:00:00".to_string()); // optional, None counts up to now

    match statistics_api::statistics_get(&config, from, to).await {
        Ok(stats) => {
            println!("Statistics from 2026-11-01 to 2026-11-30");
            println!("Recipients: {}", stats.recipients.unwrap_or_default());
            println!("Delivered: {}", stats.delivered.unwrap_or_default());
            println!("Opened: {}", stats.opened.unwrap_or_default());
            println!("Clicked: {}", stats.clicked.unwrap_or_default());
            println!("Bounced: {}", stats.bounced.unwrap_or_default());
            println!("Unsubscribed: {}", stats.unsubscribed.unwrap_or_default());
        }
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
