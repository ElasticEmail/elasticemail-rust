# Upload Contacts

This guide shows how to upload contacts from a CSV file with the Rust SDK.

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

In your own project, change the file path in the code to where your file is.

## Let's dig into the code

Put the code below in `src/main.rs`.

Import the modules you need:

```rust
use std::path::Path;

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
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

Prepare a CSV file. The only required column is `Email`; `FirstName`, `LastName`, `Status` and consent columns are optional:

```csv
Email
john@domain.com
```

Point at the file. This path points at the sample file in this repository; change it to your own file.

```rust
let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/contacts.csv");
```

Call `contacts_api::contacts_import_post` with the file, the list to add the contacts to and the file's text encoding. The SDK sends the file's raw bytes as the request body. `list_name` is optional: with `None` the contacts are added to all contacts only.

```rust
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
```

## The whole code to copy and paste

```rust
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
```

## Run the code

In your own project:

```bash
cargo run
```

Or from a clone of this repository:

```bash
cargo run --example uploadContacts
```
