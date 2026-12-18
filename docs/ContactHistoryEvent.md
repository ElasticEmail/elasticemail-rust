# ContactHistoryEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_type** | [**models::ContactHistoryEventType**](ContactHistoryEventType.md) |  | 
**event_date** | **String** | When it happened. | 
**channel_name** | Option<**String**> | The name of the channel or campaign of the email the event concerns, when there is one. | [optional]
**template_name** | Option<**String**> | The name of the template of the email the event concerns, when it is known. | [optional]
**ip_address** | Option<**String**> | The IP address the event came from, when recorded. | [optional]
**country** | Option<**String**> | The country the event came from, when known. | [optional]
**data** | Option<**String**> | More about the event, when recorded. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


