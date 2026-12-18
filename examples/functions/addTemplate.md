# Add Template

This guide shows how to create a new email template with the Rust SDK.

*Required Access Level: ModifyTemplates*

## What's a template?
A template is a saved email body and subject that you can reuse in campaigns and sends.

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
use ElasticEmail::apis::{templates_api, Error};
use ElasticEmail::models::{TemplateBodyPart, TemplateBodyType, TemplateScope, TemplateToSave};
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

Describe the template: name, default subject, body parts and scope. `TemplateScope::Personal` keeps it in this account; `TemplateScope::Global` shares it with your sub-accounts.

```rust
let template = TemplateToSave {
    subject: Some("Default subject".to_string()),
    body: Some(vec![
        TemplateBodyPart {
            content: Some("<p>My template</p>".to_string()),
            charset: Some("utf-8".to_string()),
            ..TemplateBodyPart::new(TemplateBodyType::Html)
        },
        TemplateBodyPart {
            content: Some("My template".to_string()),
            charset: Some("utf-8".to_string()),
            ..TemplateBodyPart::new(TemplateBodyType::PlainText)
        },
    ]),
    ..TemplateToSave::new("My new template".to_string(), TemplateScope::Personal)
};
```

Call `templates_api::templates_post` to create it:

```rust
match templates_api::templates_post(&config, template).await {
    Ok(response) => println!("{:#?}", response.data),
    Err(Error::ResponseError(e)) => match e.entity {
        Some(templates_api::TemplatesPostError::DefaultResponse(problem)) => {
            eprintln!("Elastic Email API error {}: {}", e.status, problem.code)
        }
        _ => eprintln!("Elastic Email API error {}: {}", e.status, e.content),
    },
    Err(e) => eprintln!("Request failed: {e}"),
}
```

## The whole code to copy and paste

```rust
//! Add Template
//!
//! Creates a template with an HTML and a plain-text body.
//!
//! Required Access Level: ModifyTemplates
//!
//! Set ELASTICEMAIL_API_KEY, then run:
//!     cargo run --example addTemplate

// Example names match the other SDKs (camelCase), so allow the crate name.
#![allow(non_snake_case)]

use ElasticEmail::apis::configuration::{ApiKey, Configuration};
use ElasticEmail::apis::{templates_api, Error};
use ElasticEmail::models::{TemplateBodyPart, TemplateBodyType, TemplateScope, TemplateToSave};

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

    let template = TemplateToSave {
        subject: Some("Default subject".to_string()),
        body: Some(vec![
            TemplateBodyPart {
                content: Some("<p>My template</p>".to_string()),
                charset: Some("utf-8".to_string()),
                ..TemplateBodyPart::new(TemplateBodyType::Html)
            },
            TemplateBodyPart {
                content: Some("My template".to_string()),
                charset: Some("utf-8".to_string()),
                ..TemplateBodyPart::new(TemplateBodyType::PlainText)
            },
        ]),
        ..TemplateToSave::new("My new template".to_string(), TemplateScope::Personal)
    };

    match templates_api::templates_post(&config, template).await {
        Ok(response) => println!("{:#?}", response.data),
        Err(Error::ResponseError(e)) => match e.entity {
            Some(templates_api::TemplatesPostError::DefaultResponse(problem)) => {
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
cargo run --example addTemplate
```
