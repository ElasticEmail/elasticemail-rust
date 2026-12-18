<!-- BEGIN GENERATED:logo -->
<div align="center">

<img src=".github/ee-logo.png" alt="Elastic Email" width="96" />
<!-- END GENERATED:logo -->

# Elastic Email Rust SDK

<!-- BEGIN GENERATED:header -->
The official Rust client library for the [Elastic Email](https://elasticemail.com) REST API v5.

[![crates.io](https://img.shields.io/crates/v/ElasticEmail?logo=rust&label=crates.io&color=DEA584)](https://crates.io/crates/ElasticEmail)
[![crates.io downloads](https://img.shields.io/crates/d/ElasticEmail?logo=rust&label=downloads&color=DEA584)](https://crates.io/crates/ElasticEmail)
[![docs.rs](https://img.shields.io/docsrs/ElasticEmail?logo=docsdotrs&label=docs.rs)](https://docs.rs/ElasticEmail)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-DEA584?logo=rust)](https://www.rust-lang.org)
[![API](https://img.shields.io/badge/API-v5-0A7BBB)](https://docs.elasticemail.com/docs/api-reference/v5)
[![OpenAPI Generator](https://img.shields.io/badge/generated%20by-OpenAPI%20Generator-6BA539?logo=openapiinitiative&logoColor=white)](https://openapi-generator.tech)
[![MCP](https://img.shields.io/badge/MCP-compatible-5A45FF)](#use-with-ai-agents)
[![License: MIT](https://img.shields.io/github/license/ElasticEmail/elasticemail-rust?color=yellow)](LICENSE)

[![Latest release](https://img.shields.io/github/v/release/ElasticEmail/elasticemail-rust?logo=github&label=release)](https://github.com/ElasticEmail/elasticemail-rust/releases)
[![Last commit](https://img.shields.io/github/last-commit/ElasticEmail/elasticemail-rust?logo=github)](https://github.com/ElasticEmail/elasticemail-rust/commits/master)
[![Open issues](https://img.shields.io/github/issues/ElasticEmail/elasticemail-rust?logo=github)](https://github.com/ElasticEmail/elasticemail-rust/issues)
[![GitHub stars](https://img.shields.io/github/stars/ElasticEmail/elasticemail-rust?style=flat&logo=github)](https://github.com/ElasticEmail/elasticemail-rust/stargazers)

[What it does](#what-it-does) •
[Installation](#installation) •
[Quick start](#quick-start) •
[Examples](#more-examples) •
[API reference](#api-reference) •
[Models](#models) •
[Contributing](#contributing)

</div>

---
<!-- END GENERATED:header -->

<p align="center">
  <img src=".github/quickstart.gif" alt="Sending a transactional email and loading delivery statistics with the Elastic Email Rust SDK" width="820" />
</p>

## What it does

Elastic Email sends email for businesses: the receipts, password resets and other messages an app sends one at a time, and the newsletters and campaigns that go out to a whole contact list.

This library lets your own software use Elastic Email without anyone opening the Elastic Email app. It could send an order confirmation the moment someone buys, add every new sign-up to a mailing list, pause a campaign when a product sells out, or put last week's open and click numbers on your company dashboard.

You'll need an Elastic Email account with an API key, and someone comfortable writing Rust. If you'd rather have an AI assistant such as Claude do this work, see [Use with AI agents](#use-with-ai-agents). That route needs no programming.

## What you can do

You can send one email or thousands, with your own content or a saved template, and attach files. Every send gets a transaction ID that you can use later to see what happened to it.

Contacts can be added, updated, imported from a CSV file and exported. You can group them into lists, or into segments that follow a rule, such as everyone who opened an email in the last 30 days. Campaigns go out to those lists and segments, and you can schedule them, pause them or split-test versions against each other.

Statistics show how many emails were delivered, opened, clicked or bounced, for the whole account or for one campaign, and the event log has the same detail for each message. Addresses that bounced or unsubscribed go on a suppression list, so you don't email them again by mistake. You can also check that addresses are valid before you send to them.

Elastic Email can tell your software when something happens to a message, such as a delivery, an open or a bounce, by posting it to a web address you choose (a webhook). Email that arrives at your domain can be forwarded or passed to your server too.

Setup is covered as well: verifying your sending domains, managing API keys, and running sub-accounts for clients or teams.

### For Rust developers

- **Transactional and bulk email.** Send single messages, bulk campaigns or CSV merge-file sends.
- **Contacts, lists and segments.** Add, update, import, export and bulk-delete contacts.
- **Campaigns and automations.** Create, update, pause and trigger automations for a contact.
- **Templates, files and attachments.** Manage templates and uploaded files.
- **Domains.** Verify sending domains and check SPF, DKIM, tracking and certificate status.
- **Safe retries.** Pass an `Idempotency-Key` on email sends so a retried request is never sent or charged twice.
- **Webhooks and inbound routes.** Receive delivery events, optionally signed with HMAC-SHA256 and sent as JSON, and route incoming mail.
- **Statistics, events and suppressions.** Track delivery, bounces, complaints and unsubscribes.
- **Subaccounts and security.** Manage subaccounts and API keys.
- **Async.** Every endpoint is an `async fn` built on [reqwest](https://crates.io/crates/reqwest), with typed models powered by [serde](https://serde.rs).

## How it works

<p align="center">
  <img src=".github/how-it-works.svg" alt="Your app calls the Elastic Email REST API through this SDK, AI agents use the hosted MCP server, and Elastic Email posts message events to your webhook endpoint" width="900" />
</p>

Your program talks to Elastic Email through this library, using an API key. AI assistants such as Claude can do many of the same things through the Elastic Email MCP server. When something happens to a message you sent, Elastic Email can post the news straight to your server as a webhook, or your program can read it from the event log later. Webhooks can be signed, so your server can check they really came from Elastic Email.

## Requirements

| Tool | Version |
| --- | --- |
| Rust | 1.75 or later (crate uses edition 2021) |
| Cargo | Any version that ships with your Rust toolchain |
| Async runtime | [Tokio](https://tokio.rs) (required by reqwest) |

You'll also need an Elastic Email **API key**. You can create one in your [API settings](https://app.elasticemail.com/marketing/settings/new/manage-api). Each endpoint's documentation lists the access level it needs.

## Installation

Install the [`ElasticEmail`](https://crates.io/crates/ElasticEmail) crate from crates.io:

```bash
cargo add ElasticEmail
cargo add tokio --features macros,rt-multi-thread
```

Or add it to your `Cargo.toml`:

<!-- BEGIN GENERATED:install -->
```toml
[dependencies]
ElasticEmail = "5.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```
<!-- END GENERATED:install -->

Cargo pulls in the SDK's dependencies ([reqwest](https://crates.io/crates/reqwest), [serde](https://crates.io/crates/serde), [serde_json](https://crates.io/crates/serde_json), [serde_with](https://crates.io/crates/serde_with), [serde_repr](https://crates.io/crates/serde_repr), [tokio](https://crates.io/crates/tokio), [tokio-util](https://crates.io/crates/tokio-util), [url](https://crates.io/crates/url) and [uuid](https://crates.io/crates/uuid)) for you.

## Quick start

> [!IMPORTANT]
> Elastic Email only sends from verified domains. Before your first send, [verify your sending domain](https://docs.elasticemail.com/docs/verify-domain) and use an address on that domain as the sender.

### Configure the client

```rust
use ElasticEmail::apis::configuration::{ApiKey, Configuration};

let config = Configuration {
    api_key: Some(ApiKey {
        prefix: None,
        key: std::env::var("ELASTICEMAIL_API_KEY")?,
    }),
    ..Default::default() // base_path defaults to https://api.elasticemail.com/v5
};
```

> [!TIP]
> Keep your API key out of source code. Load it from an environment variable, a `.env` file (e.g. with [dotenvy](https://crates.io/crates/dotenvy)) or a secrets manager.

### Send a transactional email

```rust
use ElasticEmail::apis::emails_api::{self, EmailsTransactionalPostError};
use ElasticEmail::apis::Error;
use ElasticEmail::models::{
    EmailBodyPart, EmailBodyType, EmailContent, TransactionalEmail, TransactionalEmailRecipients,
};

let content = EmailContent {
    from: Some("My App <no-reply@yourdomain.com>".to_string()),
    subject: Some("Welcome aboard!".to_string()),
    body: Some(vec![
        EmailBodyPart {
            content: Some("<h1>Hello!</h1><p>Thanks for signing up.</p>".to_string()),
            ..EmailBodyPart::new(EmailBodyType::Html)
        },
        EmailBodyPart {
            content: Some("Hello! Thanks for signing up.".to_string()),
            ..EmailBodyPart::new(EmailBodyType::PlainText)
        },
    ]),
    ..EmailContent::new()
};

let message = TransactionalEmail::new(
    TransactionalEmailRecipients::new(vec!["john.doe@example.com".to_string()]),
    content,
);

match emails_api::emails_transactional_post(&config, message).await {
    // Every response is an envelope; the result is in `data`.
    Ok(result) => println!(
        "Sent. TransactionId: {}, MessageId: {}",
        result.data.transaction_id,
        result.data.message_id.unwrap_or_default()
    ),
    // Errors are application/problem+json with a stable `code`, e.g. validation_failed.
    Err(Error::ResponseError(e)) => match e.entity {
        Some(EmailsTransactionalPostError::DefaultResponse(problem)) => {
            eprintln!("Elastic Email API error {}: {}", e.status.as_u16(), problem.code)
        }
        _ => eprintln!("Elastic Email API error {}: {}", e.status.as_u16(), e.content),
    },
    Err(e) => eprintln!("Request failed: {e}"),
}
```

The `from` address must use a domain you've [verified in your Elastic Email account](https://docs.elasticemail.com/docs/verify-domain).

### Retry a send safely (Idempotency-Key)

Use the `*_with_idempotency_key_and_x_elastic_email_impersonate_as` variant of a send to make it safe to retry after a timeout or a network error (pass `None` as the last argument to send from your own account rather than a sub-account). If the first request already went through, the retry gets the stored response (same `TransactionId` and `MessageId`), and nothing is sent or charged twice.

```rust
// uuid = { version = "1", features = ["v4"] }
let key = uuid::Uuid::new_v4().to_string(); // one new key per logical send

let mut attempts = 0;
let result = loop {
    match emails_api::emails_transactional_post_with_idempotency_key_and_x_elastic_email_impersonate_as(
        &config,
        message.clone(),
        Some(&key),
        None,
    )
    .await
    {
        // Network error or timeout: retry with the same key and the same message.
        Err(Error::Reqwest(_)) if attempts < 3 => attempts += 1,
        other => break other?,
    }
};
```

Reuse a key only to retry the same send, with the same message, within 24 hours; the same variants of `emails_post`, `emails_transactional_with_attachments_post`, `emails_with_attachments_post` and `emails_merge_file_post` work the same way. The same key with a different message returns `422` (`idempotency_key_reused`), a retry while the first request is still running returns `409` (`idempotency_key_in_progress`), and `503` (`idempotency_key_unconfirmed`) means the key couldn't be checked, so wait for `Retry-After` and retry with the same key. `emails_transactional_post` and the other plain functions send no key.

### Send from a template with merge fields

```rust
use ElasticEmail::models::EmailMergeField;

let content = EmailContent {
    from: Some("My App <no-reply@yourdomain.com>".to_string()),
    template_name: Some("welcome-template".to_string()),
    merge: Some(vec![EmailMergeField {
        value: Some("John".to_string()),
        ..EmailMergeField::new("firstname".to_string())
    }]),
    ..EmailContent::new()
};

let message = TransactionalEmail::new(
    TransactionalEmailRecipients::new(vec!["john.doe@example.com".to_string()]),
    content,
);

emails_api::emails_transactional_post(&config, message).await?;
```

### Using a proxy or custom timeout

`Configuration.client` is a regular `reqwest::Client`, so you can configure proxies, timeouts and TLS with the reqwest builder (add `reqwest = "0.12"` to your dependencies):

```rust
use std::time::Duration;

let client = reqwest::Client::builder()
    .proxy(reqwest::Proxy::all("http://myProxyUrl:80/")?)
    .timeout(Duration::from_secs(600))
    .build()?;

let config = Configuration { client, ..config };
```

### Create a signed webhook

Webhooks can sign every request with HMAC-SHA256 and send events as a `POST` with a JSON body. Both options are set when you create the webhook and can't be changed later. Webhooks created without them keep working as unsigned `GET` requests.

```rust
use ElasticEmail::apis::webhooks_api;
use ElasticEmail::models::{WebhookDelivery, WebhookEventsToAdd, WebhookToAdd};

let payload = WebhookToAdd {
    events: Some(Box::new(WebhookEventsToAdd {
        sent: Some(Some(true)),
        opened: Some(Some(true)),
        clicked: Some(Some(true)),
        ..WebhookEventsToAdd::new()
    })),
    signing_enabled: Some(Some(true)),
    delivery_method: Some(WebhookDelivery::PostJson),
    ..WebhookToAdd::new(
        "my-webhook".to_string(),
        "https://your-app.example.com/webhook".to_string(),
    )
};

let webhook = webhooks_api::webhooks_post(&config, payload).await?.data;
// Returned only now: store it, e.g. as ELASTICEMAIL_WEBHOOK_SECRET.
println!("Signing secret: {}", webhook.signing_secret.unwrap_or_default());
```

`SigningSecret` is returned only when the webhook is created and when you rotate it with `webhooks_api::webhooks_by_webhookid_secret_rotate_post`, so store it right away. Each signed request carries `X-ElasticEmail-Timestamp` and `X-ElasticEmail-Signature: v1=<hex>`, where the signature is `hex(HMAC-SHA256(secret, "{timestamp}\n{METHOD}\n{path and query}\n{raw body}"))`. Verify it against the raw body before you parse the JSON, reject timestamps more than 5 minutes old, and compare in constant time. The [webhooks guide](https://github.com/ElasticEmail/elasticemail-examples/blob/main/docs/webhooks.md) and the [examples repository](https://github.com/ElasticEmail/elasticemail-examples) have ready-made handlers.

## More examples

More complete, runnable samples are in the **[Elastic Email examples repository](https://github.com/ElasticEmail/elasticemail-examples)**. It covers transactional email, SMTP, webhooks, inbound email, contacts and serverless platforms across 20+ languages and frameworks.

- 🦀 [Rust examples](https://github.com/ElasticEmail/elasticemail-examples/tree/main/rust-elasticemail-examples) (standalone Tokio binaries and an Axum app)
- 📂 [All examples](https://github.com/ElasticEmail/elasticemail-examples)

This repository also has one short example per API task in [`examples/`](examples), each with a step-by-step walkthrough. Run them by name, e.g. `cargo run --example sendTransactionalEmails` with `ELASTICEMAIL_API_KEY` set. [examples/README.md](examples/README.md) explains the setup.

<details>
<summary><strong>Examples in this repository</strong></summary>

| Example | Walkthrough |
| --- | --- |
| [addCampaign](examples/functions/addCampaign.rs) | [readme](examples/functions/addCampaign.md) |
| [addContacts](examples/functions/addContacts.rs) | [readme](examples/functions/addContacts.md) |
| [addList](examples/functions/addList.rs) | [readme](examples/functions/addList.md) |
| [addTemplate](examples/functions/addTemplate.rs) | [readme](examples/functions/addTemplate.md) |
| [deleteCampaign](examples/functions/deleteCampaign.rs) | [readme](examples/functions/deleteCampaign.md) |
| [deleteContact](examples/functions/deleteContact.rs) | [readme](examples/functions/deleteContact.md) |
| [deleteContacts](examples/functions/deleteContacts.rs) | [readme](examples/functions/deleteContacts.md) |
| [deleteList](examples/functions/deleteList.rs) | [readme](examples/functions/deleteList.md) |
| [deleteTemplate](examples/functions/deleteTemplate.rs) | [readme](examples/functions/deleteTemplate.md) |
| [exportContacts](examples/functions/exportContacts.rs) | [readme](examples/functions/exportContacts.md) |
| [loadCampaign](examples/functions/loadCampaign.rs) | [readme](examples/functions/loadCampaign.md) |
| [loadCampaignsStats](examples/functions/loadCampaignsStats.rs) | [readme](examples/functions/loadCampaignsStats.md) |
| [loadChannelsStats](examples/functions/loadChannelsStats.rs) | [readme](examples/functions/loadChannelsStats.md) |
| [loadList](examples/functions/loadList.rs) | [readme](examples/functions/loadList.md) |
| [loadStatistics](examples/functions/loadStatistics.rs) | [readme](examples/functions/loadStatistics.md) |
| [loadTemplate](examples/functions/loadTemplate.rs) | [readme](examples/functions/loadTemplate.md) |
| [sendBulkEmails](examples/functions/sendBulkEmails.rs) | [readme](examples/functions/sendBulkEmails.md) |
| [sendTransactionalEmails](examples/functions/sendTransactionalEmails.rs) | [readme](examples/functions/sendTransactionalEmails.md) |
| [sendTransactionalEmailsWithAttachment](examples/functions/sendTransactionalEmailsWithAttachment.rs) | [readme](examples/functions/sendTransactionalEmailsWithAttachment.md) |
| [updateCampaign](examples/functions/updateCampaign.rs) | [readme](examples/functions/updateCampaign.md) |
| [uploadContacts](examples/functions/uploadContacts.rs) | [readme](examples/functions/uploadContacts.md) |

</details>

## Authentication

| Scheme | Header | Used for |
| --- | --- | --- |
| `apikey` | `X-Auth-Token` | All API calls (set `Configuration.api_key`) |

The key goes out as the `X-Auth-Token` header on every request. Leave `ApiKey.prefix` as `None`: Elastic Email expects the bare key.

## Use with AI agents

Elastic Email hosts an MCP server at `https://mcp.elasticemail.com`. Connect Claude, Cursor, VS Code or another MCP client to it and sign in with your Elastic Email account, or send an API key in the `X-Auth-Token` header. The assistant can then send email, manage contacts, lists, segments and campaigns, and read campaign statistics for you. Setup for each client is in [elasticemail-mcp-server](https://github.com/ElasticEmail/elasticemail-mcp-server).

Things to ask an agent once it's connected:

- "How did my campaigns do this month? Rank them by click rate."
- "Add jane@example.com and tom@example.com to the Newsletter list."
- "Send a test of the Spring Sale template to me at me@example.com."
- "Pause the Black Friday campaign and tell me how many people it has reached so far."

## API limits

<!-- BEGIN GENERATED:api-limits -->
- Up to **20 concurrent connections** per account. Past the rate limit the API returns `429` with the code `rate_limited`: wait the `poll.after_seconds` it gives and retry
- A request with no response for about **50 seconds** fails with a gateway error (`5xx`)
- Up to **50 recipients** per `POST /emails/transactional` and **1000 contacts or suppressions** per upload (`413` above that). For more recipients, send one bulk `POST /emails`
<!-- END GENERATED:api-limits -->

## API reference

<!-- BEGIN GENERATED:api-reference -->
All URIs are relative to `https://api.elasticemail.com/v5`. The SDK covers **130 endpoints** across 16 API modules: `campaigns_api`, `contacts_api`, `domains_api`, `emails_api`, `events_api`, `files_api`, `inbound_routes_api`, `lists_api`, `security_api`, `segments_api`, `statistics_api`, `sub_accounts_api`, `suppressions_api`, `templates_api`, `verifications_api` and `webhooks_api`. Each endpoint is a free `async fn` in `ElasticEmail::apis::<module>` that takes `&Configuration` as its first argument.

<details>
<summary><strong>Show all endpoints</strong></summary>


All URIs are relative to *https://api.elasticemail.com/v5*

Class | Method | HTTP request | Description
------------ | ------------- | ------------- | -------------
*CampaignsApi* | [**campaigns_automation_by_automationname_trigger_post**](docs/CampaignsApi.md#campaigns_automation_by_automationname_trigger_post) | **POST** /campaigns/automation/{automationName}/trigger | Trigger Automation for Contact
*CampaignsApi* | [**campaigns_by_campaignname_delete**](docs/CampaignsApi.md#campaigns_by_campaignname_delete) | **DELETE** /campaigns/{campaignName} | Delete Campaign
*CampaignsApi* | [**campaigns_by_campaignname_get**](docs/CampaignsApi.md#campaigns_by_campaignname_get) | **GET** /campaigns/{campaignName} | Load Campaign
*CampaignsApi* | [**campaigns_by_campaignname_pause_put**](docs/CampaignsApi.md#campaigns_by_campaignname_pause_put) | **PUT** /campaigns/{campaignName}/pause | Pause Campaign
*CampaignsApi* | [**campaigns_by_campaignname_put**](docs/CampaignsApi.md#campaigns_by_campaignname_put) | **PUT** /campaigns/{campaignName} | Update Campaign
*CampaignsApi* | [**campaigns_get**](docs/CampaignsApi.md#campaigns_get) | **GET** /campaigns | List Campaigns
*CampaignsApi* | [**campaigns_post**](docs/CampaignsApi.md#campaigns_post) | **POST** /campaigns | Add Campaign
*ContactsApi* | [**contacts_by_email_delete**](docs/ContactsApi.md#contacts_by_email_delete) | **DELETE** /contacts/{email} | Delete Contact
*ContactsApi* | [**contacts_by_email_get**](docs/ContactsApi.md#contacts_by_email_get) | **GET** /contacts/{email} | Get Contact
*ContactsApi* | [**contacts_by_email_history_get**](docs/ContactsApi.md#contacts_by_email_history_get) | **GET** /contacts/{email}/history | Load Contact History
*ContactsApi* | [**contacts_by_email_patch**](docs/ContactsApi.md#contacts_by_email_patch) | **PATCH** /contacts/{email} | Update Contact
*ContactsApi* | [**contacts_delete_by_rule_post**](docs/ContactsApi.md#contacts_delete_by_rule_post) | **POST** /contacts/delete/by-rule | Delete Contacts by Rule
*ContactsApi* | [**contacts_delete_post**](docs/ContactsApi.md#contacts_delete_post) | **POST** /contacts/delete | Delete Contacts
*ContactsApi* | [**contacts_export_all_post**](docs/ContactsApi.md#contacts_export_all_post) | **POST** /contacts/export/all | Export All Contacts
*ContactsApi* | [**contacts_export_by_id_status_get**](docs/ContactsApi.md#contacts_export_by_id_status_get) | **GET** /contacts/export/{id}/status | Get Contact Export Status
*ContactsApi* | [**contacts_export_by_rule_post**](docs/ContactsApi.md#contacts_export_by_rule_post) | **POST** /contacts/export/by-rule | Export Contacts by Rule
*ContactsApi* | [**contacts_export_post**](docs/ContactsApi.md#contacts_export_post) | **POST** /contacts/export | Export Contacts
*ContactsApi* | [**contacts_get**](docs/ContactsApi.md#contacts_get) | **GET** /contacts | List Contacts
*ContactsApi* | [**contacts_import_from_url_post**](docs/ContactsApi.md#contacts_import_from_url_post) | **POST** /contacts/import/from-url | Import Contacts from URL
*ContactsApi* | [**contacts_import_post**](docs/ContactsApi.md#contacts_import_post) | **POST** /contacts/import | Import Contacts
*ContactsApi* | [**contacts_post**](docs/ContactsApi.md#contacts_post) | **POST** /contacts | Add Contacts
*DomainsApi* | [**domains_by_domain_delete**](docs/DomainsApi.md#domains_by_domain_delete) | **DELETE** /domains/{domain} | Delete Domain
*DomainsApi* | [**domains_by_domain_dkim_post**](docs/DomainsApi.md#domains_by_domain_dkim_post) | **POST** /domains/{domain}/dkim | Generate DKIM Keys
*DomainsApi* | [**domains_by_domain_get**](docs/DomainsApi.md#domains_by_domain_get) | **GET** /domains/{domain} | Load Domain
*DomainsApi* | [**domains_by_domain_put**](docs/DomainsApi.md#domains_by_domain_put) | **PUT** /domains/{domain} | Update Domain
*DomainsApi* | [**domains_by_domain_restricted_get**](docs/DomainsApi.md#domains_by_domain_restricted_get) | **GET** /domains/{domain}/restricted | Check Domain Restriction
*DomainsApi* | [**domains_by_domain_verification_put**](docs/DomainsApi.md#domains_by_domain_verification_put) | **PUT** /domains/{domain}/verification | Verify Domain
*DomainsApi* | [**domains_by_email_default_patch**](docs/DomainsApi.md#domains_by_email_default_patch) | **PATCH** /domains/{email}/default | Set Default Sender
*DomainsApi* | [**domains_get**](docs/DomainsApi.md#domains_get) | **GET** /domains | List Domains
*DomainsApi* | [**domains_post**](docs/DomainsApi.md#domains_post) | **POST** /domains | Add Domain
*EmailsApi* | [**emails_by_messageid_view_get**](docs/EmailsApi.md#emails_by_messageid_view_get) | **GET** /emails/{messageId}/view | View Email
*EmailsApi* | [**emails_by_transactionid_status_get**](docs/EmailsApi.md#emails_by_transactionid_status_get) | **GET** /emails/{transactionId}/status | Get Send Status
*EmailsApi* | [**emails_merge_file_post**](docs/EmailsApi.md#emails_merge_file_post) | **POST** /emails/merge-file | Send Email To A CSV File
*EmailsApi* | [**emails_merge_file_post_with_idempotency_key**](docs/EmailsApi.md#emails_merge_file_post_with_idempotency_key) | **POST** /emails/merge-file | Send Email To A CSV File (with Idempotency-Key)
*EmailsApi* | [**emails_post**](docs/EmailsApi.md#emails_post) | **POST** /emails | Send Bulk Email
*EmailsApi* | [**emails_post_with_idempotency_key**](docs/EmailsApi.md#emails_post_with_idempotency_key) | **POST** /emails | Send Bulk Email (with Idempotency-Key)
*EmailsApi* | [**emails_transactional_post**](docs/EmailsApi.md#emails_transactional_post) | **POST** /emails/transactional | Send Transactional Email
*EmailsApi* | [**emails_transactional_post_with_idempotency_key**](docs/EmailsApi.md#emails_transactional_post_with_idempotency_key) | **POST** /emails/transactional | Send Transactional Email (with Idempotency-Key)
*EmailsApi* | [**emails_transactional_with_attachments_post**](docs/EmailsApi.md#emails_transactional_with_attachments_post) | **POST** /emails/transactional/with-attachments | Send Transactional Email With Attachments
*EmailsApi* | [**emails_transactional_with_attachments_post_with_idempotency_key**](docs/EmailsApi.md#emails_transactional_with_attachments_post_with_idempotency_key) | **POST** /emails/transactional/with-attachments | Send Transactional Email With Attachments (with Idempotency-Key)
*EmailsApi* | [**emails_with_attachments_post**](docs/EmailsApi.md#emails_with_attachments_post) | **POST** /emails/with-attachments | Send Bulk Email With Attachments
*EmailsApi* | [**emails_with_attachments_post_with_idempotency_key**](docs/EmailsApi.md#emails_with_attachments_post_with_idempotency_key) | **POST** /emails/with-attachments | Send Bulk Email With Attachments (with Idempotency-Key)
*EventsApi* | [**events_by_transactionid_get**](docs/EventsApi.md#events_by_transactionid_get) | **GET** /events/{transactionId} | List Transaction Events
*EventsApi* | [**events_channels_by_name_export_post**](docs/EventsApi.md#events_channels_by_name_export_post) | **POST** /events/channels/{name}/export | Export Channel Events
*EventsApi* | [**events_channels_by_name_get**](docs/EventsApi.md#events_channels_by_name_get) | **GET** /events/channels/{name} | List Channel Events
*EventsApi* | [**events_channels_export_by_id_status_get**](docs/EventsApi.md#events_channels_export_by_id_status_get) | **GET** /events/channels/export/{id}/status | Get Channel Event Export Status
*EventsApi* | [**events_export_by_id_status_get**](docs/EventsApi.md#events_export_by_id_status_get) | **GET** /events/export/{id}/status | Get Event Export Status
*EventsApi* | [**events_export_post**](docs/EventsApi.md#events_export_post) | **POST** /events/export | Export Events
*EventsApi* | [**events_get**](docs/EventsApi.md#events_get) | **GET** /events | List Events
*EventsApi* | [**events_messages_by_msgid_get**](docs/EventsApi.md#events_messages_by_msgid_get) | **GET** /events/messages/{msgid} | Load Message Event History
*FilesApi* | [**files_by_name_delete**](docs/FilesApi.md#files_by_name_delete) | **DELETE** /files/{name} | Delete File
*FilesApi* | [**files_by_name_get**](docs/FilesApi.md#files_by_name_get) | **GET** /files/{name} | Download File
*FilesApi* | [**files_by_name_info_get**](docs/FilesApi.md#files_by_name_info_get) | **GET** /files/{name}/info | Load File Details
*FilesApi* | [**files_get**](docs/FilesApi.md#files_get) | **GET** /files | List Files
*FilesApi* | [**files_post**](docs/FilesApi.md#files_post) | **POST** /files | Upload File
*InboundRoutesApi* | [**inboundroutes_by_routeid_delete**](docs/InboundRoutesApi.md#inboundroutes_by_routeid_delete) | **DELETE** /inbound-routes/{routeId} | Delete Inbound Route
*InboundRoutesApi* | [**inboundroutes_by_routeid_get**](docs/InboundRoutesApi.md#inboundroutes_by_routeid_get) | **GET** /inbound-routes/{routeId} | Load Inbound Route
*InboundRoutesApi* | [**inboundroutes_by_routeid_patch**](docs/InboundRoutesApi.md#inboundroutes_by_routeid_patch) | **PATCH** /inbound-routes/{routeId} | Update Inbound Route
*InboundRoutesApi* | [**inboundroutes_get**](docs/InboundRoutesApi.md#inboundroutes_get) | **GET** /inbound-routes | List Inbound Routes
*InboundRoutesApi* | [**inboundroutes_order_put**](docs/InboundRoutesApi.md#inboundroutes_order_put) | **PUT** /inbound-routes/order | Change Inbound Route Order
*InboundRoutesApi* | [**inboundroutes_post**](docs/InboundRoutesApi.md#inboundroutes_post) | **POST** /inbound-routes | Add Inbound Route
*ListsApi* | [**lists_by_listname_contacts_all_post**](docs/ListsApi.md#lists_by_listname_contacts_all_post) | **POST** /lists/{listName}/contacts/all | Add All Contacts to List
*ListsApi* | [**lists_by_listname_contacts_by_rule_post**](docs/ListsApi.md#lists_by_listname_contacts_by_rule_post) | **POST** /lists/{listName}/contacts/by-rule | Add Contacts to List by Rule
*ListsApi* | [**lists_by_listname_contacts_get**](docs/ListsApi.md#lists_by_listname_contacts_get) | **GET** /lists/{listName}/contacts | List Contacts in List
*ListsApi* | [**lists_by_listname_contacts_post**](docs/ListsApi.md#lists_by_listname_contacts_post) | **POST** /lists/{listName}/contacts | Add Contacts to List
*ListsApi* | [**lists_by_listname_contacts_remove_all_post**](docs/ListsApi.md#lists_by_listname_contacts_remove_all_post) | **POST** /lists/{listName}/contacts/remove/all | Remove All Contacts from List
*ListsApi* | [**lists_by_listname_contacts_remove_by_rule_post**](docs/ListsApi.md#lists_by_listname_contacts_remove_by_rule_post) | **POST** /lists/{listName}/contacts/remove/by-rule | Remove Contacts from List by Rule
*ListsApi* | [**lists_by_listname_contacts_remove_post**](docs/ListsApi.md#lists_by_listname_contacts_remove_post) | **POST** /lists/{listName}/contacts/remove | Remove Contacts from List
*ListsApi* | [**lists_by_listname_delete**](docs/ListsApi.md#lists_by_listname_delete) | **DELETE** /lists/{listName} | Delete List
*ListsApi* | [**lists_by_listname_get**](docs/ListsApi.md#lists_by_listname_get) | **GET** /lists/{listName} | Get List
*ListsApi* | [**lists_by_listname_patch**](docs/ListsApi.md#lists_by_listname_patch) | **PATCH** /lists/{listName} | Update List
*ListsApi* | [**lists_get**](docs/ListsApi.md#lists_get) | **GET** /lists | List Lists
*ListsApi* | [**lists_post**](docs/ListsApi.md#lists_post) | **POST** /lists | Add List
*SecurityApi* | [**security_apikeys_by_name_delete**](docs/SecurityApi.md#security_apikeys_by_name_delete) | **DELETE** /security/apikeys/{name} | Delete API Key
*SecurityApi* | [**security_apikeys_by_name_get**](docs/SecurityApi.md#security_apikeys_by_name_get) | **GET** /security/apikeys/{name} | Load API Key
*SecurityApi* | [**security_apikeys_by_name_patch**](docs/SecurityApi.md#security_apikeys_by_name_patch) | **PATCH** /security/apikeys/{name} | Update API Key
*SecurityApi* | [**security_apikeys_get**](docs/SecurityApi.md#security_apikeys_get) | **GET** /security/apikeys | List API Keys
*SecurityApi* | [**security_apikeys_post**](docs/SecurityApi.md#security_apikeys_post) | **POST** /security/apikeys | Add API Key
*SecurityApi* | [**security_smtp_by_name_delete**](docs/SecurityApi.md#security_smtp_by_name_delete) | **DELETE** /security/smtp/{name} | Delete SMTP Credential
*SecurityApi* | [**security_smtp_by_name_get**](docs/SecurityApi.md#security_smtp_by_name_get) | **GET** /security/smtp/{name} | Load SMTP Credential
*SecurityApi* | [**security_smtp_by_name_patch**](docs/SecurityApi.md#security_smtp_by_name_patch) | **PATCH** /security/smtp/{name} | Update SMTP Credential
*SecurityApi* | [**security_smtp_get**](docs/SecurityApi.md#security_smtp_get) | **GET** /security/smtp | List SMTP Credentials
*SecurityApi* | [**security_smtp_post**](docs/SecurityApi.md#security_smtp_post) | **POST** /security/smtp | Add SMTP Credential
*SegmentsApi* | [**segments_by_segmentname_delete**](docs/SegmentsApi.md#segments_by_segmentname_delete) | **DELETE** /segments/{segmentName} | Delete Segment
*SegmentsApi* | [**segments_by_segmentname_get**](docs/SegmentsApi.md#segments_by_segmentname_get) | **GET** /segments/{segmentName} | Get Segment
*SegmentsApi* | [**segments_by_segmentname_patch**](docs/SegmentsApi.md#segments_by_segmentname_patch) | **PATCH** /segments/{segmentName} | Update Segment
*SegmentsApi* | [**segments_get**](docs/SegmentsApi.md#segments_get) | **GET** /segments | List Segments
*SegmentsApi* | [**segments_post**](docs/SegmentsApi.md#segments_post) | **POST** /segments | Add Segment
*StatisticsApi* | [**statistics_campaigns_by_name_get**](docs/StatisticsApi.md#statistics_campaigns_by_name_get) | **GET** /statistics/campaigns/{name} | Load Campaign Statistics
*StatisticsApi* | [**statistics_campaigns_get**](docs/StatisticsApi.md#statistics_campaigns_get) | **GET** /statistics/campaigns | List Campaign Statistics
*StatisticsApi* | [**statistics_channels_by_name_get**](docs/StatisticsApi.md#statistics_channels_by_name_get) | **GET** /statistics/channels/{name} | Load Channel Statistics
*StatisticsApi* | [**statistics_channels_get**](docs/StatisticsApi.md#statistics_channels_get) | **GET** /statistics/channels | List Channel Statistics
*StatisticsApi* | [**statistics_get**](docs/StatisticsApi.md#statistics_get) | **GET** /statistics | Load Account Statistics
*SubAccountsApi* | [**subaccounts_by_email_credits_patch**](docs/SubAccountsApi.md#subaccounts_by_email_credits_patch) | **PATCH** /subaccounts/{email}/credits | Change Subaccount Credits
*SubAccountsApi* | [**subaccounts_by_email_credits_patch_with_idempotency_key**](docs/SubAccountsApi.md#subaccounts_by_email_credits_patch_with_idempotency_key) | **PATCH** /subaccounts/{email}/credits | Change Subaccount Credits (with Idempotency-Key)
*SubAccountsApi* | [**subaccounts_by_email_delete**](docs/SubAccountsApi.md#subaccounts_by_email_delete) | **DELETE** /subaccounts/{email} | Request Subaccount Deletion
*SubAccountsApi* | [**subaccounts_by_email_get**](docs/SubAccountsApi.md#subaccounts_by_email_get) | **GET** /subaccounts/{email} | Load Subaccount
*SubAccountsApi* | [**subaccounts_by_email_settings_email_patch**](docs/SubAccountsApi.md#subaccounts_by_email_settings_email_patch) | **PATCH** /subaccounts/{email}/settings/email | Update Subaccount Email Settings
*SubAccountsApi* | [**subaccounts_get**](docs/SubAccountsApi.md#subaccounts_get) | **GET** /subaccounts | List Subaccounts
*SubAccountsApi* | [**subaccounts_post**](docs/SubAccountsApi.md#subaccounts_post) | **POST** /subaccounts | Add Subaccount
*SuppressionsApi* | [**suppressions_bounces_get**](docs/SuppressionsApi.md#suppressions_bounces_get) | **GET** /suppressions/bounces | List Bounced Suppressions
*SuppressionsApi* | [**suppressions_bounces_import_post**](docs/SuppressionsApi.md#suppressions_bounces_import_post) | **POST** /suppressions/bounces/import | Import Bounced Suppressions
*SuppressionsApi* | [**suppressions_bounces_post**](docs/SuppressionsApi.md#suppressions_bounces_post) | **POST** /suppressions/bounces | Add Bounced Suppressions
*SuppressionsApi* | [**suppressions_by_email_delete**](docs/SuppressionsApi.md#suppressions_by_email_delete) | **DELETE** /suppressions/{email} | Delete Suppression
*SuppressionsApi* | [**suppressions_by_email_get**](docs/SuppressionsApi.md#suppressions_by_email_get) | **GET** /suppressions/{email} | Get Suppression
*SuppressionsApi* | [**suppressions_complaints_get**](docs/SuppressionsApi.md#suppressions_complaints_get) | **GET** /suppressions/complaints | List Complaint Suppressions
*SuppressionsApi* | [**suppressions_complaints_import_post**](docs/SuppressionsApi.md#suppressions_complaints_import_post) | **POST** /suppressions/complaints/import | Import Complaint Suppressions
*SuppressionsApi* | [**suppressions_complaints_post**](docs/SuppressionsApi.md#suppressions_complaints_post) | **POST** /suppressions/complaints | Add Complaint Suppressions
*SuppressionsApi* | [**suppressions_get**](docs/SuppressionsApi.md#suppressions_get) | **GET** /suppressions | List Suppressions
*SuppressionsApi* | [**suppressions_post**](docs/SuppressionsApi.md#suppressions_post) | **POST** /suppressions | Add Suppressions
*SuppressionsApi* | [**suppressions_unsubscribes_get**](docs/SuppressionsApi.md#suppressions_unsubscribes_get) | **GET** /suppressions/unsubscribes | List Unsubscribed Suppressions
*SuppressionsApi* | [**suppressions_unsubscribes_import_post**](docs/SuppressionsApi.md#suppressions_unsubscribes_import_post) | **POST** /suppressions/unsubscribes/import | Import Unsubscribed Suppressions
*SuppressionsApi* | [**suppressions_unsubscribes_post**](docs/SuppressionsApi.md#suppressions_unsubscribes_post) | **POST** /suppressions/unsubscribes | Add Unsubscribed Suppressions
*TemplatesApi* | [**templates_by_templatename_delete**](docs/TemplatesApi.md#templates_by_templatename_delete) | **DELETE** /templates/{templateName} | Delete Template
*TemplatesApi* | [**templates_by_templatename_get**](docs/TemplatesApi.md#templates_by_templatename_get) | **GET** /templates/{templateName} | Get Template
*TemplatesApi* | [**templates_by_templatename_put**](docs/TemplatesApi.md#templates_by_templatename_put) | **PUT** /templates/{templateName} | Update Template
*TemplatesApi* | [**templates_categories_list_get**](docs/TemplatesApi.md#templates_categories_list_get) | **GET** /templates/categories/list | List Templates by Category
*TemplatesApi* | [**templates_get**](docs/TemplatesApi.md#templates_get) | **GET** /templates | List Templates
*TemplatesApi* | [**templates_post**](docs/TemplatesApi.md#templates_post) | **POST** /templates | Add Template
*VerificationsApi* | [**verifications_by_email_delete**](docs/VerificationsApi.md#verifications_by_email_delete) | **DELETE** /verifications/{email} | Delete Email Verification
*VerificationsApi* | [**verifications_by_email_get**](docs/VerificationsApi.md#verifications_by_email_get) | **GET** /verifications/{email} | Get Email Verification
*VerificationsApi* | [**verifications_by_email_post**](docs/VerificationsApi.md#verifications_by_email_post) | **POST** /verifications/{email} | Verify Email
*VerificationsApi* | [**verifications_files_by_id_delete**](docs/VerificationsApi.md#verifications_files_by_id_delete) | **DELETE** /verifications/files/{id} | Delete Verification File
*VerificationsApi* | [**verifications_files_by_id_download_get**](docs/VerificationsApi.md#verifications_files_by_id_download_get) | **GET** /verifications/files/{id}/download | Get Verification File Download
*VerificationsApi* | [**verifications_files_by_id_get**](docs/VerificationsApi.md#verifications_files_by_id_get) | **GET** /verifications/files/{id} | Get Verification File
*VerificationsApi* | [**verifications_files_by_id_results_get**](docs/VerificationsApi.md#verifications_files_by_id_results_get) | **GET** /verifications/files/{id}/results | List Verification File Results
*VerificationsApi* | [**verifications_files_by_id_start_post**](docs/VerificationsApi.md#verifications_files_by_id_start_post) | **POST** /verifications/files/{id}/start | Start Verification File
*VerificationsApi* | [**verifications_files_get**](docs/VerificationsApi.md#verifications_files_get) | **GET** /verifications/files | List Verification Files
*VerificationsApi* | [**verifications_files_post**](docs/VerificationsApi.md#verifications_files_post) | **POST** /verifications/files | Upload Verification File
*VerificationsApi* | [**verifications_get**](docs/VerificationsApi.md#verifications_get) | **GET** /verifications | List Email Verifications
*WebhooksApi* | [**webhooks_by_webhookid_delete**](docs/WebhooksApi.md#webhooks_by_webhookid_delete) | **DELETE** /webhooks/{webhookId} | Delete Webhook
*WebhooksApi* | [**webhooks_by_webhookid_get**](docs/WebhooksApi.md#webhooks_by_webhookid_get) | **GET** /webhooks/{webhookId} | Load Webhook
*WebhooksApi* | [**webhooks_by_webhookid_patch**](docs/WebhooksApi.md#webhooks_by_webhookid_patch) | **PATCH** /webhooks/{webhookId} | Update Webhook
*WebhooksApi* | [**webhooks_by_webhookid_secret_rotate_post**](docs/WebhooksApi.md#webhooks_by_webhookid_secret_rotate_post) | **POST** /webhooks/{webhookId}/secret/rotate | Rotate Webhook Signing Secret
*WebhooksApi* | [**webhooks_get**](docs/WebhooksApi.md#webhooks_get) | **GET** /webhooks | List Webhooks
*WebhooksApi* | [**webhooks_post**](docs/WebhooksApi.md#webhooks_post) | **POST** /webhooks | Add Webhook


</details>
<!-- END GENERATED:api-reference -->

## Models

<!-- BEGIN GENERATED:models -->
<details>
<summary><strong>Show all 221 models</strong></summary>

 - [AccessLevel](docs/AccessLevel.md)
 - [Api5Actor](docs/Api5Actor.md)
 - [Api5AgentNote](docs/Api5AgentNote.md)
 - [Api5Blocker](docs/Api5Blocker.md)
 - [Api5DnsRecord](docs/Api5DnsRecord.md)
 - [Api5Envelope](docs/Api5Envelope.md)
 - [Api5Meta](docs/Api5Meta.md)
 - [Api5NextStep](docs/Api5NextStep.md)
 - [Api5Operation](docs/Api5Operation.md)
 - [Api5Page](docs/Api5Page.md)
 - [Api5Poll](docs/Api5Poll.md)
 - [Api5Problem](docs/Api5Problem.md)
 - [Api5RequestBody](docs/Api5RequestBody.md)
 - [Api5RequestPart](docs/Api5RequestPart.md)
 - [Api5State](docs/Api5State.md)
 - [ApiKeyChanges](docs/ApiKeyChanges.md)
 - [ApiKeyDetails](docs/ApiKeyDetails.md)
 - [ApiKeyDetailsApi5Envelope](docs/ApiKeyDetailsApi5Envelope.md)
 - [ApiKeyDetailsListApi5Envelope](docs/ApiKeyDetailsListApi5Envelope.md)
 - [ApiKeyPreset](docs/ApiKeyPreset.md)
 - [ApiKeyToAdd](docs/ApiKeyToAdd.md)
 - [BulkEmail](docs/BulkEmail.md)
 - [BulkEmailRecipient](docs/BulkEmailRecipient.md)
 - [CampaignContent](docs/CampaignContent.md)
 - [CampaignDeliveryOptimization](docs/CampaignDeliveryOptimization.md)
 - [CampaignDetails](docs/CampaignDetails.md)
 - [CampaignDetailsApi5Envelope](docs/CampaignDetailsApi5Envelope.md)
 - [CampaignDetailsListApi5Envelope](docs/CampaignDetailsListApi5Envelope.md)
 - [CampaignOptions](docs/CampaignOptions.md)
 - [CampaignRecipients](docs/CampaignRecipients.md)
 - [CampaignSplitOptimization](docs/CampaignSplitOptimization.md)
 - [CampaignSplitOptions](docs/CampaignSplitOptions.md)
 - [CampaignStatus](docs/CampaignStatus.md)
 - [CampaignToSave](docs/CampaignToSave.md)
 - [CampaignUtm](docs/CampaignUtm.md)
 - [ChannelStatisticsSummary](docs/ChannelStatisticsSummary.md)
 - [ChannelStatisticsSummaryApi5Envelope](docs/ChannelStatisticsSummaryApi5Envelope.md)
 - [ChannelStatisticsSummaryListApi5Envelope](docs/ChannelStatisticsSummaryListApi5Envelope.md)
 - [ConsentTracking](docs/ConsentTracking.md)
 - [ContactActivity](docs/ContactActivity.md)
 - [ContactAddOutcome](docs/ContactAddOutcome.md)
 - [ContactAddition](docs/ContactAddition.md)
 - [ContactAdditions](docs/ContactAdditions.md)
 - [ContactAdditionsApi5Envelope](docs/ContactAdditionsApi5Envelope.md)
 - [ContactChanges](docs/ContactChanges.md)
 - [ContactConsent](docs/ContactConsent.md)
 - [ContactCustomField](docs/ContactCustomField.md)
 - [ContactDeleteOutcome](docs/ContactDeleteOutcome.md)
 - [ContactDeletion](docs/ContactDeletion.md)
 - [ContactDeletions](docs/ContactDeletions.md)
 - [ContactDeletionsApi5Envelope](docs/ContactDeletionsApi5Envelope.md)
 - [ContactDetails](docs/ContactDetails.md)
 - [ContactDetailsApi5Envelope](docs/ContactDetailsApi5Envelope.md)
 - [ContactDetailsListApi5Envelope](docs/ContactDetailsListApi5Envelope.md)
 - [ContactExport](docs/ContactExport.md)
 - [ContactExportApi5Envelope](docs/ContactExportApi5Envelope.md)
 - [ContactExportCompressionFormat](docs/ContactExportCompressionFormat.md)
 - [ContactExportFileFormat](docs/ContactExportFileFormat.md)
 - [ContactExportStatus](docs/ContactExportStatus.md)
 - [ContactExportStatusApi5Envelope](docs/ContactExportStatusApi5Envelope.md)
 - [ContactHistoryEvent](docs/ContactHistoryEvent.md)
 - [ContactHistoryEventListApi5Envelope](docs/ContactHistoryEventListApi5Envelope.md)
 - [ContactHistoryEventType](docs/ContactHistoryEventType.md)
 - [ContactImport](docs/ContactImport.md)
 - [ContactImportApi5Envelope](docs/ContactImportApi5Envelope.md)
 - [ContactImportFromUrl](docs/ContactImportFromUrl.md)
 - [ContactSelectionByEmails](docs/ContactSelectionByEmails.md)
 - [ContactSelectionByRule](docs/ContactSelectionByRule.md)
 - [ContactSource](docs/ContactSource.md)
 - [ContactStatus](docs/ContactStatus.md)
 - [ContactToAdd](docs/ContactToAdd.md)
 - [ContactsDeleted](docs/ContactsDeleted.md)
 - [ContactsDeletedApi5Envelope](docs/ContactsDeletedApi5Envelope.md)
 - [ContactsToAdd](docs/ContactsToAdd.md)
 - [CreditChange](docs/CreditChange.md)
 - [DomainBounces](docs/DomainBounces.md)
 - [DomainCertificate](docs/DomainCertificate.md)
 - [DomainCertificateStatus](docs/DomainCertificateStatus.md)
 - [DomainDetails](docs/DomainDetails.md)
 - [DomainDetailsApi5Envelope](docs/DomainDetailsApi5Envelope.md)
 - [DomainDetailsListApi5Envelope](docs/DomainDetailsListApi5Envelope.md)
 - [DomainDkimRecord](docs/DomainDkimRecord.md)
 - [DomainDkimRecordApi5Envelope](docs/DomainDkimRecordApi5Envelope.md)
 - [DomainDnsChecks](docs/DomainDnsChecks.md)
 - [DomainRestriction](docs/DomainRestriction.md)
 - [DomainRestrictionApi5Envelope](docs/DomainRestrictionApi5Envelope.md)
 - [DomainToAdd](docs/DomainToAdd.md)
 - [DomainToUpdate](docs/DomainToUpdate.md)
 - [DomainTracking](docs/DomainTracking.md)
 - [DomainTrackingStatus](docs/DomainTrackingStatus.md)
 - [DomainTrackingType](docs/DomainTrackingType.md)
 - [EmailBodyPart](docs/EmailBodyPart.md)
 - [EmailBodyType](docs/EmailBodyType.md)
 - [EmailContent](docs/EmailContent.md)
 - [EmailEncoding](docs/EmailEncoding.md)
 - [EmailFailureReason](docs/EmailFailureReason.md)
 - [EmailHeader](docs/EmailHeader.md)
 - [EmailMergeField](docs/EmailMergeField.md)
 - [EmailMessage](docs/EmailMessage.md)
 - [EmailMessageApi5Envelope](docs/EmailMessageApi5Envelope.md)
 - [EmailMessageAttachment](docs/EmailMessageAttachment.md)
 - [EmailMessageStatus](docs/EmailMessageStatus.md)
 - [EmailOptions](docs/EmailOptions.md)
 - [EmailPredictedVerificationStatus](docs/EmailPredictedVerificationStatus.md)
 - [EmailRecipientFailure](docs/EmailRecipientFailure.md)
 - [EmailSendResult](docs/EmailSendResult.md)
 - [EmailSendResultApi5Envelope](docs/EmailSendResultApi5Envelope.md)
 - [EmailSettings](docs/EmailSettings.md)
 - [EmailSettingsChanges](docs/EmailSettingsChanges.md)
 - [EmailTransactionProgress](docs/EmailTransactionProgress.md)
 - [EmailTransactionRecipients](docs/EmailTransactionRecipients.md)
 - [EmailTransactionStatus](docs/EmailTransactionStatus.md)
 - [EmailTransactionStatusApi5Envelope](docs/EmailTransactionStatusApi5Envelope.md)
 - [EmailUtm](docs/EmailUtm.md)
 - [EmailVerification](docs/EmailVerification.md)
 - [EmailVerificationApi5Envelope](docs/EmailVerificationApi5Envelope.md)
 - [EmailVerificationListApi5Envelope](docs/EmailVerificationListApi5Envelope.md)
 - [EmailVerificationStatus](docs/EmailVerificationStatus.md)
 - [EmailsToSuppress](docs/EmailsToSuppress.md)
 - [EventDetails](docs/EventDetails.md)
 - [EventDetailsListApi5Envelope](docs/EventDetailsListApi5Envelope.md)
 - [EventExport](docs/EventExport.md)
 - [EventExportApi5Envelope](docs/EventExportApi5Envelope.md)
 - [EventExportCompressionFormat](docs/EventExportCompressionFormat.md)
 - [EventExportFileFormat](docs/EventExportFileFormat.md)
 - [EventExportStatus](docs/EventExportStatus.md)
 - [EventExportStatusApi5Envelope](docs/EventExportStatusApi5Envelope.md)
 - [EventHorizon](docs/EventHorizon.md)
 - [EventMessageCategory](docs/EventMessageCategory.md)
 - [EventOrderBy](docs/EventOrderBy.md)
 - [EventType](docs/EventType.md)
 - [InboundAction](docs/InboundAction.md)
 - [InboundFilterType](docs/InboundFilterType.md)
 - [InboundRouteChanges](docs/InboundRouteChanges.md)
 - [InboundRouteDetails](docs/InboundRouteDetails.md)
 - [InboundRouteDetailsApi5Envelope](docs/InboundRouteDetailsApi5Envelope.md)
 - [InboundRouteDetailsListApi5Envelope](docs/InboundRouteDetailsListApi5Envelope.md)
 - [InboundRouteOrder](docs/InboundRouteOrder.md)
 - [InboundRouteToAdd](docs/InboundRouteToAdd.md)
 - [ListChanges](docs/ListChanges.md)
 - [ListContactChange](docs/ListContactChange.md)
 - [ListContactChanges](docs/ListContactChanges.md)
 - [ListContactChangesApi5Envelope](docs/ListContactChangesApi5Envelope.md)
 - [ListContactEmails](docs/ListContactEmails.md)
 - [ListContactOutcome](docs/ListContactOutcome.md)
 - [ListContactRule](docs/ListContactRule.md)
 - [ListDetails](docs/ListDetails.md)
 - [ListDetailsApi5Envelope](docs/ListDetailsApi5Envelope.md)
 - [ListDetailsListApi5Envelope](docs/ListDetailsListApi5Envelope.md)
 - [ListToAdd](docs/ListToAdd.md)
 - [ListedTemplateScope](docs/ListedTemplateScope.md)
 - [MergeFileEmail](docs/MergeFileEmail.md)
 - [MessageEvent](docs/MessageEvent.md)
 - [MessageEventHistory](docs/MessageEventHistory.md)
 - [MessageEventHistoryApi5Envelope](docs/MessageEventHistoryApi5Envelope.md)
 - [NewApiKey](docs/NewApiKey.md)
 - [NewApiKeyApi5Envelope](docs/NewApiKeyApi5Envelope.md)
 - [NewSmtpCredential](docs/NewSmtpCredential.md)
 - [NewSmtpCredentialApi5Envelope](docs/NewSmtpCredentialApi5Envelope.md)
 - [SegmentChanges](docs/SegmentChanges.md)
 - [SegmentDetails](docs/SegmentDetails.md)
 - [SegmentDetailsApi5Envelope](docs/SegmentDetailsApi5Envelope.md)
 - [SegmentDetailsListApi5Envelope](docs/SegmentDetailsListApi5Envelope.md)
 - [SegmentToAdd](docs/SegmentToAdd.md)
 - [SmtpCredentialChanges](docs/SmtpCredentialChanges.md)
 - [SmtpCredentialDetails](docs/SmtpCredentialDetails.md)
 - [SmtpCredentialDetailsApi5Envelope](docs/SmtpCredentialDetailsApi5Envelope.md)
 - [SmtpCredentialDetailsListApi5Envelope](docs/SmtpCredentialDetailsListApi5Envelope.md)
 - [SmtpCredentialToAdd](docs/SmtpCredentialToAdd.md)
 - [StatisticsSummary](docs/StatisticsSummary.md)
 - [StatisticsSummaryApi5Envelope](docs/StatisticsSummaryApi5Envelope.md)
 - [StoredFile](docs/StoredFile.md)
 - [StoredFileApi5Envelope](docs/StoredFileApi5Envelope.md)
 - [StoredFileListApi5Envelope](docs/StoredFileListApi5Envelope.md)
 - [SubaccountCreated](docs/SubaccountCreated.md)
 - [SubaccountCreatedApi5Envelope](docs/SubaccountCreatedApi5Envelope.md)
 - [SubaccountDetails](docs/SubaccountDetails.md)
 - [SubaccountDetailsApi5Envelope](docs/SubaccountDetailsApi5Envelope.md)
 - [SubaccountDetailsListApi5Envelope](docs/SubaccountDetailsListApi5Envelope.md)
 - [SubaccountStatus](docs/SubaccountStatus.md)
 - [SubaccountToAdd](docs/SubaccountToAdd.md)
 - [Suppression](docs/Suppression.md)
 - [SuppressionApi5Envelope](docs/SuppressionApi5Envelope.md)
 - [SuppressionImport](docs/SuppressionImport.md)
 - [SuppressionImportApi5Envelope](docs/SuppressionImportApi5Envelope.md)
 - [SuppressionListApi5Envelope](docs/SuppressionListApi5Envelope.md)
 - [SuppressionType](docs/SuppressionType.md)
 - [SuppressionsAdded](docs/SuppressionsAdded.md)
 - [SuppressionsAddedApi5Envelope](docs/SuppressionsAddedApi5Envelope.md)
 - [SuppressionsToAdd](docs/SuppressionsToAdd.md)
 - [TemplateBodyPart](docs/TemplateBodyPart.md)
 - [TemplateBodyType](docs/TemplateBodyType.md)
 - [TemplateCategoryItem](docs/TemplateCategoryItem.md)
 - [TemplateCategoryItemListApi5Envelope](docs/TemplateCategoryItemListApi5Envelope.md)
 - [TemplateDetails](docs/TemplateDetails.md)
 - [TemplateDetailsApi5Envelope](docs/TemplateDetailsApi5Envelope.md)
 - [TemplateDetailsListApi5Envelope](docs/TemplateDetailsListApi5Envelope.md)
 - [TemplateListCategory](docs/TemplateListCategory.md)
 - [TemplateScope](docs/TemplateScope.md)
 - [TemplateToSave](docs/TemplateToSave.md)
 - [TemplateType](docs/TemplateType.md)
 - [TransactionalEmail](docs/TransactionalEmail.md)
 - [TransactionalEmailRecipients](docs/TransactionalEmailRecipients.md)
 - [VerificationFile](docs/VerificationFile.md)
 - [VerificationFileApi5Envelope](docs/VerificationFileApi5Envelope.md)
 - [VerificationFileDownload](docs/VerificationFileDownload.md)
 - [VerificationFileDownloadApi5Envelope](docs/VerificationFileDownloadApi5Envelope.md)
 - [VerificationFileListApi5Envelope](docs/VerificationFileListApi5Envelope.md)
 - [VerificationFileStart](docs/VerificationFileStart.md)
 - [VerificationFileStartApi5Envelope](docs/VerificationFileStartApi5Envelope.md)
 - [VerificationFileState](docs/VerificationFileState.md)
 - [VerificationFileUpload](docs/VerificationFileUpload.md)
 - [WebhookChanges](docs/WebhookChanges.md)
 - [WebhookDelivery](docs/WebhookDelivery.md)
 - [WebhookDetails](docs/WebhookDetails.md)
 - [WebhookDetailsApi5Envelope](docs/WebhookDetailsApi5Envelope.md)
 - [WebhookDetailsListApi5Envelope](docs/WebhookDetailsListApi5Envelope.md)
 - [WebhookEventChanges](docs/WebhookEventChanges.md)
 - [WebhookEvents](docs/WebhookEvents.md)
 - [WebhookEventsToAdd](docs/WebhookEventsToAdd.md)
 - [WebhookToAdd](docs/WebhookToAdd.md)


</details>
<!-- END GENERATED:models -->

## Documentation

The Rust API docs are published on **[docs.rs](https://docs.rs/ElasticEmail)**. Every API module and model also has a Markdown page in [`docs/`](docs). To browse the docs locally, run:

```bash
cargo doc --open
```

## Versioning

<!-- BEGIN GENERATED:versioning -->
The SDK follows the Elastic Email API v5. Crate versions are listed on [crates.io](https://crates.io/crates/ElasticEmail/versions) and release notes in [GitHub Releases](https://github.com/ElasticEmail/elasticemail-rust/releases).

<details>
<summary>Build details</summary>

- API version: 5.0.0
- SDK version: 5.0.0
- Generator version: 7.27.0
- Build package: `org.openapitools.codegen.languages.RustClientCodegen`

</details>
<!-- END GENERATED:versioning -->

## Contributing

<!-- BEGIN GENERATED:contributing -->
Contributions are welcome! Most of this SDK is generated from the Elastic Email OpenAPI specification, so please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

- 🐛 [Report a bug](https://github.com/ElasticEmail/elasticemail-rust/issues/new?template=bug_report.md)
- 💡 [Request a feature](https://github.com/ElasticEmail/elasticemail-rust/issues/new?template=feature_request.md)
- 🔒 [Report a security issue](SECURITY.md)

This project follows the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md).
<!-- END GENERATED:contributing -->

## Support

<!-- BEGIN GENERATED:support -->
> [!IMPORTANT]
> The fastest way to get help is the **chat widget on [elasticemail.com](https://elasticemail.com)**. Our support team can help with your account, sending, deliverability and API questions.

- 💬 [Chat with support on elasticemail.com](https://elasticemail.com) (preferred)
- 📚 [API documentation](https://docs.elasticemail.com/docs/api-reference/v5)
- 🧪 [Examples repository](https://github.com/ElasticEmail/elasticemail-examples)
- 🐛 [GitHub issues](https://github.com/ElasticEmail/elasticemail-rust/issues), for bugs in this SDK only
<!-- END GENERATED:support -->

## License

<!-- BEGIN GENERATED:license -->
Released under the [MIT License](LICENSE). Copyright © 2021–2026 Elastic Email.
<!-- END GENERATED:license -->
