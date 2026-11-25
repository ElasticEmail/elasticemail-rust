# Send Transactional Emails With Attachment

This guide shows how to send a transactional email with an attachment with the Rust SDK.

*Required Access Level: SendHttp*

## What's a transactional email?
Transactional emails are sent in response to something a user did: a sign-up, a password reset, a receipt. One transactional send takes up to 50 recipients.

## Preparation
Install Rust 1.75 or later (https://rustup.rs).

Create a project and add the SDK and Tokio:

```bash
cargo new snippet && cd snippet
cargo add ElasticEmail
cargo add tokio --features macros,rt-multi-thread
cargo add uuid --features v4
```

Set your API key in the `ELASTICEMAIL_API_KEY` environment variable. Create the key in your [API settings](https://help.elasticemail.com/en/articles/4799160-api-settings) with the access level above.

```bash
export ELASTICEMAIL_API_KEY=your-api-key
```

In your own project, change the file path in the code to where your file is.

## Let's dig into the code

Put the code below in `src/main.rs`.

Import the modules you need:

```rust
use std::path::Path;

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{emails_api, Error};
use ElasticEmail::models::{
    BodyContentType, BodyPart, EmailContent, EmailTransactionalMessageData, MessageAttachment,
    TransactionalRecipient,
};
```

Load the API key from the environment and configure the client. The API base URL defaults to `https://api.elasticemail.com/v4`.

```rust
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
```

Read the file to attach. This path points at `examples/functions/files/invoice.pdf` in this repository, which you add yourself; change it to your own file.

```rust
let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/invoice.pdf");
let invoice = match std::fs::read(&path) {
    Ok(bytes) => bytes,
    Err(e) => {
        eprintln!("Can't read the attachment {}: {e}", path.display());
        std::process::exit(1);
    }
};
```

Describe the email and add the file to `attachments`. Pass the raw bytes: the SDK base64-encodes `binary_content` for you.

```rust
let content = EmailContent {
    subject: Some("Example transactional email with attachment".to_string()),
    reply_to: Some("myemail@domain.com".to_string()),
    body: Some(vec![
        BodyPart {
            content: Some("<strong>Mail content.</strong>".to_string()),
            charset: Some("utf-8".to_string()),
            ..BodyPart::new(BodyContentType::Html)
        },
        BodyPart {
            content: Some("Mail content.".to_string()),
            charset: Some("utf-8".to_string()),
            ..BodyPart::new(BodyContentType::PlainText)
        },
    ]),
    attachments: Some(vec![MessageAttachment::new(
        invoice,
        "Invoice.pdf".to_string(),
    )]),
    ..EmailContent::new("myemail@domain.com".to_string())
};

let message = EmailTransactionalMessageData::new(
    TransactionalRecipient::new(vec!["johnsmith@domain.com".to_string()]),
    content,
);
```

Create an idempotency key for this send. It is sent as the `Idempotency-Key` header, so if you retry the same message after a timeout or a network error, Elastic Email returns the first response instead of sending the email twice. Create one key per logical send and reuse it only to retry that send with the same message.

```rust
let idempotency_key = uuid::Uuid::new_v4().to_string();
```

Call `emails_api::emails_transactional_post_with_idempotency_key` to send it, and print the `TransactionID` together with the key:

```rust
match emails_api::emails_transactional_post_with_idempotency_key(
    &config,
    message,
    Some(&idempotency_key),
)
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
```

## The whole code to copy and paste

```rust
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
    BodyContentType, BodyPart, EmailContent, EmailTransactionalMessageData, MessageAttachment,
    TransactionalRecipient,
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

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/invoice.pdf");
    let invoice = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("Can't read the attachment {}: {e}", path.display());
            std::process::exit(1);
        }
    };

    let content = EmailContent {
        subject: Some("Example transactional email with attachment".to_string()),
        reply_to: Some("myemail@domain.com".to_string()),
        body: Some(vec![
            BodyPart {
                content: Some("<strong>Mail content.</strong>".to_string()),
                charset: Some("utf-8".to_string()),
                ..BodyPart::new(BodyContentType::Html)
            },
            BodyPart {
                content: Some("Mail content.".to_string()),
                charset: Some("utf-8".to_string()),
                ..BodyPart::new(BodyContentType::PlainText)
            },
        ]),
        attachments: Some(vec![MessageAttachment::new(
            invoice,
            "Invoice.pdf".to_string(),
        )]),
        ..EmailContent::new("myemail@domain.com".to_string())
    };

    let message = EmailTransactionalMessageData::new(
        TransactionalRecipient::new(vec!["johnsmith@domain.com".to_string()]),
        content,
    );

    let idempotency_key = uuid::Uuid::new_v4().to_string();

    match emails_api::emails_transactional_post_with_idempotency_key(
        &config,
        message,
        Some(&idempotency_key),
    )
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
```

## Run the code

In your own project:

```bash
cargo run
```

Or from a clone of this repository:

```bash
cargo run --example sendTransactionalEmailsWithAttachment
```
