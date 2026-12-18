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
use ElasticEmail::models::{CampaignContent, CampaignRecipients, CampaignStatus, CampaignToSave};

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

    let campaign = CampaignToSave {
        name: Some("hello campaign update".to_string()),
        ..CampaignToSave::new(
            CampaignStatus::Draft,
            CampaignRecipients {
                list_names: Some(vec!["my list name".to_string()]),
                ..CampaignRecipients::new()
            },
            vec![CampaignContent {
                reply_to: Some("myemail@domain.com".to_string()),
                subject: Some("Hello".to_string()),
                template_name: Some("hello_template".to_string()),
                ..CampaignContent::new("myemail@domain.com".to_string())
            }],
        )
    };

    match campaigns_api::campaigns_by_campaignname_put(&config, name, campaign).await {
        Ok(response) => println!("{:#?}", response.data),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(campaigns_api::CampaignsByCampaignnamePutError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
