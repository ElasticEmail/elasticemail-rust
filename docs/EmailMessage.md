# EmailMessage

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message_id** | **String** | The email's message id. | 
**transaction_id** | **String** | The send it belongs to. | 
**from** | Option<**String**> | The sender. | [optional]
**envelope_from** | Option<**String**> | The envelope (return-path) sender. | [optional]
**to** | **String** | The recipient. | 
**subject** | Option<**String**> | The subject line. | [optional]
**body** | Option<**String**> | The body as HTML. | [optional]
**status** | [**models::EmailMessageStatus**](EmailMessageStatus.md) |  | 
**status_changed_at** | **String** | When the status last changed. | 
**sent_at** | Option<**String**> | When the email was sent, once it has been. | [optional]
**opened_at** | Option<**String**> | When the email was first opened, if it has been. | [optional]
**clicked_at** | Option<**String**> | When a link in the email was first clicked, if one has been. | [optional]
**error** | Option<**String**> | Why the email was not delivered, when it was not. | [optional]
**attachments** | [**Vec<models::EmailMessageAttachment>**](EmailMessageAttachment.md) | The files the email carried. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


