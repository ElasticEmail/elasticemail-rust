# Delete Contacts

This guide shows how to delete several contacts in one call with the Rust SDK. To delete one contact by email, see [deleteContact](deleteContact.md).

*Required Access Level: ModifyContacts*

## What's a contact?
Contacts are the recipients you send emails to. You can group them in lists and segments.

## Preparation
Install Rust 1.75 or later (https://rustup.rs).

Create a project and add the SDK and Tokio:

```bash
cargo new snippet && cd snippet
cargo add ElasticEmail
cargo add tokio --features macros,rt-multi-thread
```

Set your API key in the `ELASTICEMAIL_API_KEY` environment variable. Create the key in your [API settings](https://docs.elasticemail.com/docs/create-api-key) with the access level above.

```bash
export ELASTICEMAIL_API_KEY=your-api-key
```

## Let's dig into the code

Put the code below in `src/main.rs`.

Import the modules you need:

```rust
use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
use ElasticEmail::models::ContactSelectionByEmails;
```

Load the API key from the environment and configure the client. It is sent as the `X-Auth-Token` header, and the API base URL defaults to `https://api.elasticemail.com/v5`. Every response is an envelope with the result in `data`.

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
    ..Default::default() // base_path defaults to https://api.elasticemail.com/v5
};
```

List the email addresses to delete. To select contacts by a query instead, call `contacts_api::contacts_delete_by_rule_post` with a `ContactSelectionByRule`.

```rust
let payload = ContactSelectionByEmails::new(vec!["johnsmith@domain.com".to_string()]);
```

Call `contacts_api::contacts_delete_post` to delete them:

```rust
match contacts_api::contacts_delete_post(&config, payload).await {
    Ok(_) => println!("Contacts deleted."),
    Err(Error::ResponseError(e)) => match e.entity {
        Some(contacts_api::ContactsDeletePostError::DefaultResponse(problem)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
        }
        _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
    },
    Err(e) => eprintln!("Request failed: {e}"),
}
```

## The whole code to copy and paste

```rust
//! Delete Contacts
//!
//! Deletes several contacts in one call, by a list of email addresses.
//!
//! Required Access Level: ModifyContacts
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example deleteContacts

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
use ElasticEmail::models::ContactSelectionByEmails;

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

    let payload = ContactSelectionByEmails::new(vec!["johnsmith@domain.com".to_string()]);

    match contacts_api::contacts_delete_post(&config, payload).await {
        Ok(_) => println!("Contacts deleted."),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(contacts_api::ContactsDeletePostError::DefaultResponse(problem)) => {
                eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
            }
            _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
        },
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
cargo run --example deleteContacts
```
