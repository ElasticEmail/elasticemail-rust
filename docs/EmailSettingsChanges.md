# EmailSettingsChanges

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**requires_email_credits** | Option<**bool**> | Whether the subaccount requires email credits to send. | [optional]
**monthly_refill_credits** | Option<**i32**> | Credits refilled each month. | [optional]
**daily_send_limit** | Option<**i32**> | Maximum messages sent per day. | [optional]
**email_size_limit** | Option<**i32**> | Maximum email size in megabytes, from 1 to the parent's limit; an existing value may be retained. | [optional]
**max_contacts** | Option<**i32**> | Maximum contacts, or zero to use the parent's limit. | [optional]
**enable_private_ip_purchase** | Option<**bool**> | Whether the subaccount may purchase a private IP. | [optional]
**pool_name** | Option<**String**> | The sending pool name. | [optional]
**valid_sender_domain_only** | Option<**bool**> | Whether sending requires a verified sender domain. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


