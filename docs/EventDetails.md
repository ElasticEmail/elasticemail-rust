# EventDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**transaction_id** | **String** | Transaction identifier of the send that produced this event. | 
**message_id** | **String** | Message identifier for the recipient that produced this event. | 
**from** | **String** | Sender email address, when retained in the delivery log. | 
**to** | **String** | Recipient email address, when retained in the delivery log. | 
**subject** | **String** | Email subject, when retained in the delivery log. | 
**r#type** | [**models::EventType**](EventType.md) |  | 
**date** | **String** | UTC timestamp at which the event was recorded. | 
**channel_name** | **String** | Name of the channel that sent the message, when one was recorded. | 
**message_category** | Option<[**models::EventMessageCategory**](EventMessageCategory.md)> |  | [optional]
**next_try_on** | Option<**String**> | UTC timestamp at which a temporarily failed delivery will be retried. | [optional]
**message** | **String** | Error or bounce detail, when the event includes one. | 
**ip_address** | **String** | Sending IP address, when the event records one. | 
**pool_name** | **String** | Name of the sending IP pool, when the event records one. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


