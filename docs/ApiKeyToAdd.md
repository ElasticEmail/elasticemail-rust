# ApiKeyToAdd

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | Name to create the key under, unique among the account's keys, at most 100 characters and without /, \\, tab or line feed. | 
**access_levels** | Option<[**Vec<models::AccessLevel>**](AccessLevel.md)> | Access levels to grant. Each must be on the account's plan and held by the key making this call. SendSmtp cannot be granted to an API key: create an SMTP credential for that. | [optional]
**preset** | Option<[**models::ApiKeyPreset**](ApiKeyPreset.md)> |  | [optional]
**expires_at** | Option<**String**> | When the key stops working, in UTC; it must be in the future. Left out, the key works until it is deleted. | [optional]
**allowed_ip_ranges** | Option<**Vec<String>**> | IP addresses and ranges (single address, CIDR or a-b range) the key can be used from. Left out or empty, the key can be used from any address. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


