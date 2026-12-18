# Add Campaign

This guide shows how to create a new campaign with the Rust SDK.

*Required Access Level: ModifyCampaigns*

## What's a campaign?
When you send an email to a group of contacts with Elastic Email, we call that a campaign.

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
use ElasticEmail::apis::{campaigns_api, Error};
use ElasticEmail::models::{CampaignContent, CampaignRecipients, CampaignStatus, CampaignToSave};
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

Describe the campaign: its name, the recipients (one or more lists or segments), and the content. Here the content comes from an existing template, `hello_template`. `From` must be an address on a domain you've verified. `CampaignStatus::Draft` saves the campaign without sending it; `CampaignStatus::Active` sends it.

```rust
let campaign = CampaignToSave {
    name: Some("hello campaign".to_string()),
    ..CampaignToSave::new(
        CampaignStatus::Draft,
        CampaignRecipients {
            list_names: Some(vec!["my list name".to_string()]),
            ..CampaignRecipients::new()
        },
        vec![CampaignContent {
            reply_to: Some("myemail@domain.com".to_string()),
            subject: Some("Hello".to_string()),
            template_name: Some("hello_template".to_string()),
            ..CampaignContent::new("myemail@domain.com".to_string())
        }],
    )
};
```

Call `campaigns_api::campaigns_post` to create the campaign:

```rust
match campaigns_api::campaigns_post(&config, campaign).await {
    Ok(response) => println!("{:#?}", response.data),
    Err(Error::ResponseError(e)) => match e.entity {
        Some(campaigns_api::CampaignsPostError::DefaultResponse(problem)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
        }
        _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
    },
    Err(e) => eprintln!("Request failed: {e}"),
}
```

## The whole code to copy and paste

```rust
//! Add Campaign
//!
//! Creates a new campaign. Saved as a draft here; with another status it is sent
//! right away or at the scheduled time.
//!
//! Required Access Level: ModifyCampaigns
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example addCampaign

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{campaigns_api, Error};
use ElasticEmail::models::{CampaignContent, CampaignRecipients, CampaignStatus, CampaignToSave};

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

    let campaign = CampaignToSave {
        name: Some("hello campaign".to_string()),
        ..CampaignToSave::new(
            CampaignStatus::Draft,
            CampaignRecipients {
                list_names: Some(vec!["my list name".to_string()]),
                ..CampaignRecipients::new()
            },
            vec![CampaignContent {
                reply_to: Some("myemail@domain.com".to_string()),
                subject: Some("Hello".to_string()),
                template_name: Some("hello_template".to_string()),
                ..CampaignContent::new("myemail@domain.com".to_string())
            }],
        )
    };

    match campaigns_api::campaigns_post(&config, campaign).await {
        Ok(response) => println!("{:#?}", response.data),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(campaigns_api::CampaignsPostError::DefaultResponse(problem)) => {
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
cargo run --example addCampaign
```
