# Export Contacts

This guide shows how to export contacts to a downloadable file with the Rust SDK.

*Required Access Level: Export*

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

Set your API key in the `ELASTICEMAIL_API_KEY` environment variable. Create the key in your [API settings](https://help.elasticemail.com/en/articles/4799160-api-settings) with the access level above.

```bash
export ELASTICEMAIL_API_KEY=your-api-key
```

## Let's dig into the code

Put the code below in `src/main.rs`.

Import the modules you need:

```rust
use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
use ElasticEmail::models::{CompressionFormat, ExportFileFormats};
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

Call `contacts_api::contacts_export_post` with the export options:

- `file_format`: `Csv`, `Xml` or `Json`
- `rule`: a query that selects contacts, e.g. `Status = Engaged` (`None` exports all)
- `emails`: a list of contact emails to export instead of a rule
- `compression_format`: `None` or `Zip`
- `file_name`: the name of the file, with extension

The response holds a link to download the file once the export is ready.

```rust
match contacts_api::contacts_export_post(
    &config,
    Some(ExportFileFormats::Csv),
    None,
    None,
    Some(CompressionFormat::None),
    Some("exported.csv"),
)
.await
{
    Ok(response) => println!("{response:#?}"),
    Err(Error::ResponseError(e)) => {
        eprintln!("Elastic Email API error {}: {}", e.status, e.content)
    }
    Err(e) => eprintln!("Request failed: {e}"),
}
```

## The whole code to copy and paste

```rust
//! Export Contacts
//!
//! Exports contacts to a downloadable file and prints the download link.
//!
//! Required Access Level: Export
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example exportContacts

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{contacts_api, Error};
use ElasticEmail::models::{CompressionFormat, ExportFileFormats};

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

    match contacts_api::contacts_export_post(
        &config,
        Some(ExportFileFormats::Csv),
        None,
        None,
        Some(CompressionFormat::None),
        Some("exported.csv"),
    )
    .await
    {
        Ok(response) => println!("{response:#?}"),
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
cargo run --example exportContacts
```
