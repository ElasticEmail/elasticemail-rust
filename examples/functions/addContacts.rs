//! Add Contacts
//!
//! Adds contacts (up to 1000 per call), optionally to one or more lists.
//!
//! Required Access Level: ModifyContacts
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example addContacts

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
use ElasticEmail::models::{ContactPayload, ContactStatus};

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

    let contacts = vec![ContactPayload {
        status: Some(ContactStatus::Active),
        first_name: Some("John".to_string()),
        last_name: Some("Smith".to_string()),
        ..ContactPayload::new("johnsmith@domain.com".to_string())
    }];

    let list_names = Some(vec!["New list".to_string()]);

    match contacts_api::contacts_post(&config, contacts, list_names).await {
        Ok(response) => println!("{response:#?}"),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
