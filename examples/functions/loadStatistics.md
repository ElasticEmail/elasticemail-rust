# Load Statistics

This guide shows how to load your account's email statistics with the Rust SDK.

*Required Access Level: ViewReports*

## What do statistics show?
Statistics count what happened to your emails: recipients, delivered, opened, clicked, bounced, unsubscribed and so on.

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
use ElasticEmail::apis::{statistics_api, Error};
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

Pick the date range, in `YYYY-MM-DDThh:mm:ss` format. The start date is required; the end date is optional.

```rust
let from = "2026-11-01T00:00:00".to_string();
let to = Some("2026-11-30T00:00:00".to_string()); // optional, None counts up to now
```

Call `statistics_api::statistics_get` to load the statistics and print the totals from the response's `data`. Pass `None` as `to` to count everything since `from`.

```rust
match statistics_api::statistics_get(&config, from, to).await {
    Ok(response) => {
        let stats = response.data;
        println!("Statistics from 2026-11-01 to 2026-11-30");
        println!("Recipients: {}", stats.recipients);
        println!("Delivered: {}", stats.delivered);
        println!("Opened: {}", stats.opened);
        println!("Clicked: {}", stats.clicked);
        println!("Bounced: {}", stats.bounced);
        println!("Unsubscribed: {}", stats.unsubscribed);
    }
    Err(Error::ResponseError(e)) => match e.entity {
        Some(statistics_api::StatisticsGetError::DefaultResponse(problem)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
        }
        _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
    },
    Err(e) => eprintln!("Request failed: {e}"),
}
```

## The whole code to copy and paste

```rust
//! Load Statistics
//!
//! Loads account-wide email statistics for November 2026.
//!
//! Required Access Level: ViewReports
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example loadStatistics

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{statistics_api, Error};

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

    let from = "2026-11-01T00:00:00".to_string();
    let to = Some("2026-11-30T00:00:00".to_string()); // optional, None counts up to now

    match statistics_api::statistics_get(&config, from, to).await {
        Ok(response) => {
            let stats = response.data;
            println!("Statistics from 2026-11-01 to 2026-11-30");
            println!("Recipients: {}", stats.recipients);
            println!("Delivered: {}", stats.delivered);
            println!("Opened: {}", stats.opened);
            println!("Clicked: {}", stats.clicked);
            println!("Bounced: {}", stats.bounced);
            println!("Unsubscribed: {}", stats.unsubscribed);
        }
        Err(Error::ResponseError(e)) => match e.entity {
            Some(statistics_api::StatisticsGetError::DefaultResponse(problem)) => {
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
cargo run --example loadStatistics
```
