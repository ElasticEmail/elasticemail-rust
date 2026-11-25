//! Upload Contacts
//!
//! Uploads contacts from a local CSV file (files/contacts.csv) to a list.
//!
//! The generated `contacts_api::contacts_import_post` ignores its `file` argument
//! (multipart upload isn't generated yet), so this example sends the multipart
//! request with reqwest, reusing the SDK's client, base path and API key.
//!
//! Required Access Level: ModifyContacts
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example uploadContacts

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use std::path::Path;

use reqwest::multipart::{Form, Part};

use ElasticEmail::apis::configuration::{ApiKey, Configuration};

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

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/contacts.csv");
    let csv = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("Can't read {}: {e}", path.display());
            std::process::exit(1);
        }
    };

    let form = Form::new().part(
        "file",
        Part::bytes(csv)
            .file_name("contacts.csv")
            .mime_str("text/csv")
            .expect("valid MIME type"),
    );

    let api_key = config
        .api_key
        .as_ref()
        .map(|k| k.key.clone())
        .unwrap_or_default();

    let response = config
        .client
        .post(format!("{}/contacts/import", config.base_path))
        .header("X-ElasticEmail-ApiKey", api_key)
        .query(&[("listName", "example list"), ("encodingName", "utf-8")])
        .multipart(form)
        .send()
        .await;

    match response {
        Ok(r) if r.status().is_success() => println!("Contacts uploaded."),
        Ok(r) => {
            let status = r.status().as_u16();
            eprintln!(
                "Elastic Email API error {status}: {}",
                r.text().await.unwrap_or_default()
            )
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
