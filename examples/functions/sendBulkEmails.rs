//! Send Bulk Emails
//!
//! Sends one bulk email job with per-recipient merge fields, with an
//! Idempotency-Key so the send can be retried safely.
//!
//! Required Access Level: SendHttp
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example sendBulkEmails

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use std::collections::HashMap;

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{emails_api, Error};
use ElasticEmail::models::{
    BodyContentType, BodyPart, EmailContent, EmailMessageData, EmailRecipient,
};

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

    let recipients = vec![EmailRecipient {
        fields: Some(HashMap::from([("name".to_string(), "John".to_string())])),
        ..EmailRecipient::new("johnsmith@domain.com".to_string())
    }];

    let content = EmailContent {
        subject: Some("Example email".to_string()),
        reply_to: Some("myemail@domain.com".to_string()),
        body: Some(vec![
            BodyPart {
                content: Some("<strong>Hi {name}!</strong>".to_string()),
                charset: Some("utf-8".to_string()),
                ..BodyPart::new(BodyContentType::Html)
            },
            BodyPart {
                content: Some("Hi {name}!".to_string()),
                charset: Some("utf-8".to_string()),
                ..BodyPart::new(BodyContentType::PlainText)
            },
        ]),
        ..EmailContent::new("myemail@domain.com".to_string())
    };

    let message = EmailMessageData::new(recipients, content);

    let idempotency_key = uuid::Uuid::new_v4().to_string();

    match emails_api::emails_post_with_idempotency_key(&config, message, Some(&idempotency_key))
        .await
    {
        Ok(result) => println!(
            "Sent. TransactionID: {}, MessageID: {}, Idempotency-Key: {}",
            result.transaction_id.unwrap_or_default(),
            result.message_id.unwrap_or_default(),
            idempotency_key
        ),
        Err(Error::ResponseError(e)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, e.content)
        }
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
