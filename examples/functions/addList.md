# Add List

This guide shows how to create a new contact list with the Rust SDK.

*Required Access Level: ModifyContacts*

## What's a list?
A list is a named group of contacts. You can send a campaign to one or more lists.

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
use ElasticEmail::apis::{lists_api, Error};
use ElasticEmail::models::ListToAdd;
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

Describe the list. `emails` takes contacts that already exist in your account; leave it out to create an empty list.

```rust
let list = ListToAdd {
    allow_unsubscribe: Some(Some(true)),
    emails: Some(vec!["johnsmith@domain.com".to_string()]),
    ..ListToAdd::new("Best contacts".to_string())
};
```

Call `lists_api::lists_post` to create it:

```rust
match lists_api::lists_post(&config, list).await {
    Ok(response) => println!("{:#?}", response.data),
    Err(Error::ResponseError(e)) => match e.entity {
        Some(lists_api::ListsPostError::DefaultResponse(problem)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
        }
        _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
    },
    Err(e) => eprintln!("Request failed: {e}"),
}
```

## The whole code to copy and paste

```rust
//! Add List
//!
//! Creates a contact list, optionally with existing contacts in it.
//!
//! Required Access Level: ModifyContacts
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example addList

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{lists_api, Error};
use ElasticEmail::models::ListToAdd;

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

    let list = ListToAdd {
        allow_unsubscribe: Some(Some(true)),
        emails: Some(vec!["johnsmith@domain.com".to_string()]),
        ..ListToAdd::new("Best contacts".to_string())
    };

    match lists_api::lists_post(&config, list).await {
        Ok(response) => println!("{:#?}", response.data),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(lists_api::ListsPostError::DefaultResponse(problem)) => {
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
cargo run --example addList
```
