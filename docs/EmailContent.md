# EmailContent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**from** | Option<**String**> | The sender, with an optional name, e.g. John Doe <john@example.com>. Its domain must be verified on the account. May be left out when TemplateName names a template that has a sender. | [optional]
**reply_to** | Option<**String**> | Where replies go, with an optional name, e.g. Support <support@example.com>. | [optional]
**subject** | Option<**String**> | The subject line. | [optional]
**template_name** | Option<**String**> | Name of a template on the account to send. Body parts given as well replace the template's own. | [optional]
**body** | Option<[**Vec<models::EmailBodyPart>**](EmailBodyPart.md)> | The body, at most one part of each type. | [optional]
**merge** | Option<[**Vec<models::EmailMergeField>**](EmailMergeField.md)> | Merge fields shared by every recipient, used in the content as {name}. | [optional]
**headers** | Option<[**Vec<models::EmailHeader>**](EmailHeader.md)> | Custom email headers. | [optional]
**postback** | Option<**String**> | Value returned in the email's delivery notifications, to tie them to this send. | [optional]
**envelope_from** | Option<**String**> | The envelope (return-path) sender, with an optional name, when it should differ from From. | [optional]
**attach_files** | Option<**Vec<String>**> | Names of files already uploaded to the account, to attach. Files sent with the request itself go as parts of the operation that takes attachments, never here. | [optional]
**utm** | Option<[**models::EmailUtm**](EmailUtm.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


