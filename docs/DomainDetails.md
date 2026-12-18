# DomainDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | The domain name, e.g. example.com. | 
**is_default** | **bool** | Whether the account's default sender uses this domain. | 
**requires_verification** | **bool** | True while SPF, DKIM or the tracking domain still fail verification; emails from the domain may be delivered poorly until fixed. | 
**has_ever_been_verified** | **bool** | Whether the domain passed verification at least once. | 
**dns** | [**models::DomainDnsChecks**](DomainDnsChecks.md) |  | 
**dkim_record** | Option<[**models::DomainDkimRecord**](DomainDkimRecord.md)> |  | [optional]
**tracking** | [**models::DomainTracking**](DomainTracking.md) |  | 
**bounces** | [**models::DomainBounces**](DomainBounces.md) |  | 
**is_marked_for_deletion** | **bool** | Whether the domain's HTTPS tracking is scheduled for removal. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


