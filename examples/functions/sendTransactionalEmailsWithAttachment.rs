//! Send Transactional Emails With Attachment
//!
//! Sends one transactional email with a file attached (files/invoice.pdf), with an
//! Idempotency-Key so the send can be retried safely. Put any file at that path
//! before you run it.
//!
//! Required Access Level: SendHttp
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example sendTransactionalEmailsWithAttachment

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use std::path::Path;

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{emails_api, Error};
use ElasticEmail::models::{
    EmailBodyPart, EmailBodyType, EmailContent, TransactionalEmail, TransactionalEmailRecipients,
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
        ..Default::default() // base_path defaults to https://api.elasticemail.com/v5
    };

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/invoice.pdf");
    if !path.is_file() {
        eprintln!(
            "Can't read the attachment {}: file not found",
            path.display()
        );
        std::process::exit(1);
    }

    let content = EmailContent {
        from: Some("myemail@domain.com".to_string()),
        subject: Some("Example transactional email with attachment".to_string()),
        reply_to: Some("myemail@domain.com".to_string()),
        body: Some(vec![
            EmailBodyPart {
                content: Some("<strong>Mail content.</strong>".to_string()),
                charset: Some("utf-8".to_string()),
                ..EmailBodyPart::new(EmailBodyType::Html)
            },
            EmailBodyPart {
                content: Some("Mail content.".to_string()),
                charset: Some("utf-8".to_string()),
                ..EmailBodyPart::new(EmailBodyType::PlainText)
            },
        ]),
        ..EmailContent::new()
    };

    let message = TransactionalEmail::new(
        TransactionalEmailRecipients::new(vec!["johnsmith@domain.com".to_string()]),
        content,
    );

    let idempotency_key = uuid::Uuid::new_v4().to_string();

    match emails_api::emails_transactional_with_attachments_post_with_idempotency_key_and_x_elastic_email_impersonate_as(&config, message, vec![path], Some(&idempotency_key), None).await {
        Ok(result) => println!(
            "Sent. TransactionID: {}, MessageID: {}, Idempotency-Key: {}",
            result.data.transaction_id,
            result.data.message_id.unwrap_or_default(),
            idempotency_key
        ),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(emails_api::EmailsTransactionalWithAttachmentsPostError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
        Err(e) => eprintln!("Request failed: {e}"),
    }
}
