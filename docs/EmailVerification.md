# EmailVerification

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account** | **String** | Local part of the verified address. | 
**domain** | **String** | Domain part of the verified address. | 
**email** | **String** | Full address that was verified. | 
**suggested_spelling** | Option<**String**> | Suggested correction when the address may contain a spelling mistake. | [optional]
**disposable** | **bool** | Whether the address has a temporary domain. | 
**role** | **bool** | Whether the address is a role address, such as info@. | 
**reason** | **String** | Reasons contributing to the verification result. | 
**date_added** | **String** | UTC time at which the verification was recorded. | 
**result** | [**models::EmailVerificationStatus**](EmailVerificationStatus.md) |  | 
**predicted_score** | **f32** | Predicted deliverability score. | 
**predicted_status** | [**models::EmailPredictedVerificationStatus**](EmailPredictedVerificationStatus.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


