# InboundRouteChanges

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> | New name, at most 255 characters. Left out or null keeps the current one; a blank name is refused. | [optional]
**filter_type** | Option<[**models::InboundFilterType**](InboundFilterType.md)> |  | [optional]
**filter** | Option<**String**> | New pattern, as InboundRouteToAdd describes. Left out or null keeps the current one. | [optional]
**action** | Option<[**models::InboundAction**](InboundAction.md)> |  | [optional]
**destination** | Option<**String**> | New destination, as InboundRouteToAdd describes. Left out or null keeps the current one where it suits the action: an email address for ForwardToEmail, a URL for NotifyViaHttp and NotifyViaHttpRaw. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


