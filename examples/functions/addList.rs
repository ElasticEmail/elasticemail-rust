//! Add List
//!
//! Creates a contact list, optionally with existing contacts in it.
//!
//! Required Access Level: ModifyContacts
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example addList

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{lists_api, Error};
use ElasticEmail::models::ListToAdd;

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

    let list = ListToAdd {
        allow_unsubscribe: Some(Some(true)),
        emails: Some(vec!["johnsmith@domain.com".to_string()]),
        ..ListToAdd::new("Best contacts".to_string())
    };

    match lists_api::lists_post(&config, list).await {
        Ok(response) => println!("{:#?}", response.data),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(lists_api::ListsPostError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
