# EmailSettings

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**requires_email_credits** | **bool** | Whether the subaccount requires email credits to send. | 
**monthly_refill_credits** | **i32** | Credits refilled each month. | 
**daily_send_limit** | **i32** | Maximum messages sent per day. | 
**email_size_limit** | **i32** | Maximum email size in megabytes. | 
**max_contacts** | **i32** | Maximum contacts, or zero to use the parent's limit. | 
**enable_private_ip_purchase** | **bool** | Whether the subaccount may purchase a private IP. | 
**pool_name** | **String** | The sending pool name. | 
**valid_sender_domain_only** | Option<**bool**> | Whether sending requires a verified sender domain. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


