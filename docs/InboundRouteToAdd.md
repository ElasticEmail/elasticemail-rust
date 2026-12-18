# InboundRouteToAdd

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | Name to list the route under, at most 255 characters, unique on the account. | 
**filter_type** | [**models::InboundFilterType**](InboundFilterType.md) |  | 
**filter** | **String** | Pattern to match, at most 255 characters. An EmailAddress filter is an address at one of the account's domains, such as support@example.com, or one starting with *, such as *@example.com for every address at the domain. The domain is saved in lower case. | 
**action** | [**models::InboundAction**](InboundAction.md) |  | 
**destination** | Option<**String**> | For ForwardToEmail, the email address to forward to, which the route itself must not match. For NotifyViaHttp and NotifyViaHttpRaw, the absolute http or https URL to post to, which must lead to a public internet address. At most 255 characters. Leave it out for Stop. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


