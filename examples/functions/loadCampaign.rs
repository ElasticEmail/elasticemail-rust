//! Load Campaign
//!
//! Loads one campaign by name: its status, recipients, content and options.
//!
//! Required Access Level: ViewCampaigns
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example loadCampaign

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{campaigns_api, Error};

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

    let name = "hello campaign";

    match campaigns_api::campaigns_by_name_get(&config, name).await {
        Ok(response) => println!("{response:#?}"),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
