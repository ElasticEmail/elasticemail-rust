# MessageEventHistory

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message_id** | **String** | The message identifier that was read. | 
**transaction_id** | Option<**String**> | The transaction that sent this message, when retained event records identify it. | [optional]
**events** | [**Vec<models::MessageEvent>**](MessageEvent.md) | Every retained public event for this recipient, in chronological order. | 
**event_horizon** | [**models::EventHorizon**](EventHorizon.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


