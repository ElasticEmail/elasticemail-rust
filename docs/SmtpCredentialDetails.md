# SmtpCredentialDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | The SMTP username, an email address, unique across Elastic Email. Used in the credential's path. | 
**created_at** | **String** | When the credential was created. | 
**last_used_at** | Option<**String**> | When the credential was last used, when it has been. | [optional]
**expires_at** | Option<**String**> | When the credential stops working, when it was given an expiry. | [optional]
**allowed_ip_ranges** | **Vec<String>** | IP addresses and ranges (single address, CIDR or a-b range) the credential can be used from. Empty when it can be used from any address. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


