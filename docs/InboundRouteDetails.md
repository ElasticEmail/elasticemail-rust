# InboundRouteDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Identifier of the route, a UUID, used in its path. | 
**name** | **String** | Name the route is listed under, unique on the account. | 
**filter_type** | [**models::InboundFilterType**](InboundFilterType.md) |  | 
**filter** | **String** | Pattern the recipient address or subject is matched against, ignoring case. See FilterType for the patterns. | 
**action** | [**models::InboundAction**](InboundAction.md) |  | 
**destination** | Option<**String**> | Email address mail is forwarded to (ForwardToEmail) or URL it is posted to (NotifyViaHttp, NotifyViaHttpRaw). Absent for Stop. | [optional]
**position** | **i32** | Where the route runs among the account's routes, 1 being first. Every route whose filter matches runs, in this order, until a matching Stop route ends the run. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


