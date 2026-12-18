# MessageEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::EventType**](EventType.md) |  | 
**date** | **String** | UTC time at which the event was recorded. | 
**next_try_on** | Option<**String**> | UTC time at which a temporarily failed delivery will be retried. | [optional]
**message** | Option<**String**> | Error or bounce detail when the event includes one. | [optional]
**to** | Option<**String**> | Recipient address associated with the event. | [optional]
**message_category** | Option<[**models::EventMessageCategory**](EventMessageCategory.md)> |  | [optional]
**ip_address** | Option<**String**> | Sending IP address, when the event records one. | [optional]
**pool_name** | Option<**String**> | Name of the sending pool, when the event records one. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


