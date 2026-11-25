//! Export Contacts
//!
//! Exports contacts to a downloadable file and prints the download link.
//!
//! Required Access Level: Export
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example exportContacts

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
use ElasticEmail::models::{CompressionFormat, ExportFileFormats};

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

    match contacts_api::contacts_export_post(
        &config,
        Some(ExportFileFormats::Csv),
        None,
        None,
        Some(CompressionFormat::None),
        Some("exported.csv"),
    )
    .await
    {
        Ok(response) => println!("{response:#?}"),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
