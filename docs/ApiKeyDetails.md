# ApiKeyDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | Name of the key, unique on the account, used in its path. | 
**access_levels** | [**Vec<models::AccessLevel>**](AccessLevel.md) | Access levels the key holds. An operation the key calls is refused with forbidden unless the key holds the access level the operation names in x-access-level. | 
**created_at** | **String** | When the key was created. | 
**last_used_at** | Option<**String**> | When the key was last used, when it has been. | [optional]
**expires_at** | Option<**String**> | When the key stops working, when it was given an expiry. A key without one works until it is deleted. | [optional]
**allowed_ip_ranges** | **Vec<String>** | IP addresses and ranges (single address, CIDR or a-b range) the key can be used from. Empty when it can be used from any address. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


