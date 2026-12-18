//! Delete Campaign
//!
//! Deletes a campaign by name.
//!
//! Required Access Level: ModifyCampaigns
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example deleteCampaign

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
        ..Default::default() // base_path defaults to https://api.elasticemail.com/v5
    };

    let name = "hello campaign";

    match campaigns_api::campaigns_by_campaignname_delete(&config, name).await {
        Ok(_) => println!("Campaign deleted."),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(campaigns_api::CampaignsByCampaignnameDeleteError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
