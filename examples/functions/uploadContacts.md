# Upload Contacts

This guide shows how to upload contacts from a CSV file with the Rust SDK.

> [!NOTE]
> The generated `contacts_api::contacts_import_post` ignores its `file` argument, because the generator doesn't build multipart file uploads yet (see *Known issues* in the main README). It can only import a CSV that is already online, through `file_url`. To upload a local file, this example sends the same `POST /contacts/import` request as a multipart form with `reqwest`, reusing the SDK `Configuration` for the client, base path and API key.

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
cargo add reqwest@0.12 --features multipart
```

Set your API key in the `ELASTICEMAIL_API_KEY` environment variable. Create the key in your [API settings](https://help.elasticemail.com/en/articles/4799160-api-settings) with the access level above.

```bash
export ELASTICEMAIL_API_KEY=your-api-key
```

In your own project, change the file path in the code to where your file is.

Use `reqwest` 0.12, the version the SDK is built on, so the multipart form works with the SDK's client.

## Let's dig into the code

Put the code below in `src/main.rs`.

Import the modules you need:

```rust
use std::path::Path;

use reqwest::multipart::{Form, Part};

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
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

Prepare a CSV file. The only required column is `Email`; `FirstName`, `LastName`, `Status` and consent columns are optional:

```csv
Email
john@domain.com
```

Read the file. This path points at the sample file in this repository; change it to your own file.

```rust
let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/functions/files/contacts.csv");
let csv = match std::fs::read(&path) {
    Ok(bytes) => bytes,
    Err(e) => {
        eprintln!("Can't read {}: {e}", path.display());
        std::process::exit(1);
    }
};
```

Put the file in a multipart form, in a field named `file`:

```rust
let form = Form::new().part(
    "file",
    Part::bytes(csv)
        .file_name("contacts.csv")
        .mime_str("text/csv")
        .expect("valid MIME type"),
);
```

Send it to `POST /contacts/import` with the SDK's client, base path and API key. `listName` is optional: without it the contacts are added to all contacts only. `encodingName` is the file's text encoding.

```rust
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
```

If your CSV is already online, you can skip the multipart request and pass its URL to the SDK instead:

```rust
contacts_api::contacts_import_post(&config, Some("example list"), Some("utf-8"), Some("https://example.com/contacts.csv"), None).await?;
```

## The whole code to copy and paste

```rust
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
