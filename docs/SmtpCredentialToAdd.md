# SmtpCredentialToAdd

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | The SMTP username: a valid email address, at most 100 characters, that no credential anywhere on Elastic Email uses yet. | 
**expires_at** | Option<**String**> | When the credential stops working, in UTC; it must be in the future. Left out, it works until it is deleted. | [optional]
**allowed_ip_ranges** | Option<**Vec<String>**> | IP addresses and ranges (single address, CIDR or a-b range) the credential can be used from. Left out or empty, it can be used from any address. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


