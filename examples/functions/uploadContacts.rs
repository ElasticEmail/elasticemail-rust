//! Upload Contacts
//!
//! Uploads contacts from a local CSV file (files/contacts.csv) to a list.
//!
//! Required Access Level: ModifyContacts
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example uploadContacts

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use std::path::Path;

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};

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

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/contacts.csv");

    match contacts_api::contacts_import_post(&config, path, Some("example list"), Some("utf-8"))
        .await
    {
        Ok(_) => println!("Contacts uploaded."),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(contacts_api::ContactsImportPostError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
