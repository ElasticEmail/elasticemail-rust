//! Update Campaign
//!
//! Updates an existing campaign. Saved as a draft here; with another status it is
//! sent right away or at the scheduled time.
//!
//! Required Access Level: ModifyCampaigns
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example updateCampaign

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{campaigns_api, Error};
use ElasticEmail::models::{Campaign, CampaignRecipient, CampaignStatus, CampaignTemplate};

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

    let campaign = Campaign {
        content: Some(vec![CampaignTemplate {
            reply_to: Some("myemail@domain.com".to_string()),
            subject: Some("Hello".to_string()),
            template_name: Some("hello_template".to_string()),
            ..CampaignTemplate::new("myemail@domain.com".to_string())
        }]),
        status: Some(CampaignStatus::Draft),
        ..Campaign::new(
            "hello campaign update".to_string(),
            CampaignRecipient {
                list_names: Some(vec!["my list name".to_string()]),
                ..CampaignRecipient::new()
            },
        )
    };

    match campaigns_api::campaigns_by_name_put(&config, name, campaign).await {
        Ok(response) => println!("{response:#?}"),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
