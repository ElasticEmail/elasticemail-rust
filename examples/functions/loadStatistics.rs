//! Load Statistics
//!
//! Loads account-wide email statistics for a date range.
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

    let from = "2026-01-01T00:00:00".to_string();
    let to = Some("2026-01-31T00:00:00".to_string());

    match statistics_api::statistics_get(&config, from, to).await {
        Ok(response) => println!("{response:#?}"),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
