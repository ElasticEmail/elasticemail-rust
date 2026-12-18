# Add Contacts

This guide shows how to add new contacts to your account with the Rust SDK.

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
use ElasticEmail::models::{ContactStatus, ContactToAdd, ContactsToAdd};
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

Describe the contacts. `Email` is required; the other fields are optional. One call adds up to 1000 contacts.

```rust
let contacts = vec![ContactToAdd {
    status: Some(ContactStatus::Active),
    first_name: Some("John".to_string()),
    last_name: Some("Smith".to_string()),
    ..ContactToAdd::new("johnsmith@domain.com".to_string())
}];
```

Optionally name the lists the contacts should be added to. Leave `list_names` as `None` to add them to all contacts only.

```rust
let payload = ContactsToAdd {
    list_names: Some(vec!["New list".to_string()]),
    ..ContactsToAdd::new(contacts)
};
```

Call `contacts_api::contacts_post` to add them:

```rust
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
```

## The whole code to copy and paste

```rust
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
```

## Run the code

In your own project:

```bash
cargo run
```

Or from a clone of this repository:

```bash
cargo run --example addContacts
```
