# Rust examples

Short, runnable examples for the Elastic Email Rust SDK (`ElasticEmail` crate), one per API task. Each example is a `.rs` file with a matching `.md` walkthrough in [`functions/`](functions). The file names match the examples in the other Elastic Email SDKs, so `sendTransactionalEmails` is the same task in every language.

Cargo only finds examples on its own in `examples/*.rs`, so each file in `functions/` is registered as an `[[example]]` in the repository's `Cargo.toml`. That lets you run them by name with `cargo run --example <name>`.

## Requirements

- Rust 1.75 or later (https://rustup.rs)
- An Elastic Email API key with the access level the example needs (listed at the top of each file). Create one in your [API settings](https://help.elasticemail.com/en/articles/4799160-api-settings).
- For the send examples, a sender address on a domain you've verified. See [How to verify your domain](https://help.elasticemail.com/en/articles/4934400-how-to-verify-your-domain).

## Run an example from this repository

```bash
git clone https://github.com/ElasticEmail/elasticemail-rust.git
cd elasticemail-rust
export ELASTICEMAIL_API_KEY=your-api-key
cargo run --example sendTransactionalEmails
```

The examples read the API key from `ELASTICEMAIL_API_KEY` and stop with a message if it's not set. Before you run one, open it and replace the placeholder values: the sender (`myemail@domain.com`), the recipient (`johnsmith@domain.com`), and the list, template or campaign names.

## Use an example in your own project

Add the SDK and Tokio to your project:

```bash
cargo add ElasticEmail
cargo add tokio --features macros,rt-multi-thread
```

Then copy the example into `src/main.rs` and run `cargo run`. The send examples also need `cargo add uuid --features v4` for the idempotency key, and `uploadContacts` needs `cargo add reqwest@0.12 --features multipart`. Each `.md` file lists exactly what to add.

## Examples

| Example | What it does | Access level | Walkthrough |
| --- | --- | --- | --- |
| [addCampaign](functions/addCampaign.rs) | Creates a campaign (saved as a draft) | ModifyCampaigns | [readme](functions/addCampaign.md) |
| [addContacts](functions/addContacts.rs) | Adds contacts, optionally to lists | ModifyContacts | [readme](functions/addContacts.md) |
| [addList](functions/addList.rs) | Creates a contact list | ModifyContacts | [readme](functions/addList.md) |
| [addTemplate](functions/addTemplate.rs) | Creates a template with HTML and plain-text bodies | ModifyTemplates | [readme](functions/addTemplate.md) |
| [deleteCampaign](functions/deleteCampaign.rs) | Deletes a campaign by name | ModifyCampaigns | [readme](functions/deleteCampaign.md) |
| [deleteContact](functions/deleteContact.rs) | Deletes one contact by email | ModifyContacts | [readme](functions/deleteContact.md) |
| [deleteContacts](functions/deleteContacts.rs) | Deletes several contacts in one call | ModifyContacts | [readme](functions/deleteContacts.md) |
| [deleteList](functions/deleteList.rs) | Deletes a contact list by name | ModifyContacts | [readme](functions/deleteList.md) |
| [deleteTemplate](functions/deleteTemplate.rs) | Deletes a template by name | ModifyTemplates | [readme](functions/deleteTemplate.md) |
| [exportContacts](functions/exportContacts.rs) | Exports contacts to a downloadable CSV | Export | [readme](functions/exportContacts.md) |
| [loadCampaign](functions/loadCampaign.rs) | Loads one campaign by name | ViewCampaigns | [readme](functions/loadCampaign.md) |
| [loadCampaignsStats](functions/loadCampaignsStats.rs) | Loads statistics for your campaigns | ViewChannels | [readme](functions/loadCampaignsStats.md) |
| [loadChannelsStats](functions/loadChannelsStats.rs) | Loads statistics for your channels | ViewChannels | [readme](functions/loadChannelsStats.md) |
| [loadList](functions/loadList.rs) | Loads one contact list by name | ViewContacts | [readme](functions/loadList.md) |
| [loadStatistics](functions/loadStatistics.rs) | Loads account statistics for a date range | ViewReports | [readme](functions/loadStatistics.md) |
| [loadTemplate](functions/loadTemplate.rs) | Loads one template by name | ViewTemplates | [readme](functions/loadTemplate.md) |
| [sendBulkEmails](functions/sendBulkEmails.rs) | Sends a bulk email with merge fields | SendHttp | [readme](functions/sendBulkEmails.md) |
| [sendTransactionalEmails](functions/sendTransactionalEmails.rs) | Sends a transactional email | SendHttp | [readme](functions/sendTransactionalEmails.md) |
| [sendTransactionalEmailsWithAttachment](functions/sendTransactionalEmailsWithAttachment.rs) | Sends a transactional email with an attachment | SendHttp | [readme](functions/sendTransactionalEmailsWithAttachment.md) |
| [updateCampaign](functions/updateCampaign.rs) | Updates a campaign | ModifyCampaigns | [readme](functions/updateCampaign.md) |
| [uploadContacts](functions/uploadContacts.rs) | Uploads contacts from a CSV file | ModifyContacts | [readme](functions/uploadContacts.md) |

The send examples pass an `Idempotency-Key` and print it next to the `TransactionID`, so a retried send is never delivered twice.

`sendTransactionalEmailsWithAttachment` attaches `functions/files/invoice.pdf`, which isn't in the repository: put any file there (or change the path) before you run it. `uploadContacts` uploads [`functions/files/contacts.csv`](functions/files/contacts.csv). It sends the multipart request with `reqwest` because the generated `contacts_import_post` doesn't upload files yet; its walkthrough explains why.
