# EmailTransactionStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**transaction_id** | **String** | The send's transaction id. | 
**progress** | [**models::EmailTransactionProgress**](EmailTransactionProgress.md) |  | 
**recipient_count** | **i32** | How many recipients the send has. | 
**pending_count** | **i32** | How many emails are still waiting to be sent or retried. | 
**delivered_count** | **i32** | How many emails were delivered. | 
**failed_count** | **i32** | How many emails were not delivered; Failed says which and why. | 
**opened_count** | **i32** | How many delivered emails were opened. | 
**clicked_count** | **i32** | How many delivered emails had a link clicked. | 
**unsubscribed_count** | **i32** | How many recipients unsubscribed. | 
**abuse_report_count** | **i32** | How many recipients reported the email as spam. | 
**failed** | [**Vec<models::EmailRecipientFailure>**](EmailRecipientFailure.md) | Every recipient that was not delivered, and why. Empty when there is none. | 
**recipients** | Option<[**models::EmailTransactionRecipients**](EmailTransactionRecipients.md)> |  | [optional]
**message_ids** | Option<**Vec<String>**> | The message id of every email in the send, when includeMessageIds was asked for. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


