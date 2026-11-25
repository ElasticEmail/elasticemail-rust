//! Add Template
//!
//! Creates a template with an HTML and a plain-text body.
//!
//! Required Access Level: ModifyTemplates
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example addTemplate

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{templates_api, Error};
use ElasticEmail::models::{BodyContentType, BodyPart, TemplatePayload, TemplateScope};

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

    let template = TemplatePayload {
        subject: Some("Default subject".to_string()),
        body: Some(vec![
            BodyPart {
                content: Some("<p>My template</p>".to_string()),
                charset: Some("utf-8".to_string()),
                ..BodyPart::new(BodyContentType::Html)
            },
            BodyPart {
                content: Some("My template".to_string()),
                charset: Some("utf-8".to_string()),
                ..BodyPart::new(BodyContentType::PlainText)
            },
        ]),
        template_scope: Some(TemplateScope::Personal),
        ..TemplatePayload::new("My new template".to_string())
    };

    match templates_api::templates_post(&config, template).await {
        Ok(response) => println!("{response:#?}"),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
