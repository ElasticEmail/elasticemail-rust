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
use ElasticEmail::models::{ContactStatus, ContactToAdd, ContactsToAdd};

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

    let contacts = vec![ContactToAdd {
        status: Some(ContactStatus::Active),
        first_name: Some("John".to_string()),
        last_name: Some("Smith".to_string()),
        ..ContactToAdd::new("johnsmith@domain.com".to_string())
    }];

    let payload = ContactsToAdd {
        list_names: Some(vec!["New list".to_string()]),
        ..ContactsToAdd::new(contacts)
    };

    match contacts_api::contacts_post(&config, payload).await {
        Ok(response) => println!("{:#?}", response.data),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(contacts_api::ContactsPostError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
