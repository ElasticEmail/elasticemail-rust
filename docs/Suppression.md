# Suppression

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | **String** | Suppressed email address. | 
**r#type** | [**models::SuppressionType**](SuppressionType.md) |  | 
**friendly_error_message** | Option<**String**> | Explanation recorded when the address was suppressed, when available. | [optional]
**error_code** | Option<**i32**> | SMTP error code that caused a bounce, when available. | [optional]
**date_updated** | Option<**String**> | When the suppression was last changed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


