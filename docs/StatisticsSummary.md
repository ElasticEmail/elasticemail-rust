# StatisticsSummary

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**recipients** | **i64** | Total recipients across email and SMS sends. | 
**email_total** | **i64** | Total email recipients. | 
**sms_total** | **i64** | Total SMS recipients. | 
**delivered** | **i64** | Recipients whose messages were delivered. | 
**bounced** | **i64** | Recipients whose messages bounced, excluding messages not delivered or manually cancelled. | 
**in_progress** | **i64** | Recipients with messages still being processed. | 
**opened** | **i64** | Messages opened by their recipients. | 
**clicked** | **i64** | Messages with at least one tracked link click. | 
**unsubscribed** | **i64** | Recipients who unsubscribed. | 
**complaints** | **i64** | Messages reported as spam or abuse. | 
**inbound** | **i64** | Inbound messages received by the account. | 
**manual_cancel** | **i64** | Messages manually cancelled before delivery. | 
**not_delivered** | **i64** | Messages not delivered for reasons other than a bounce. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


