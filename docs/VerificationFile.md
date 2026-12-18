# VerificationFile

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **uuid::Uuid** | Identifier used by the file operations. | 
**file_name** | **String** | Original file name. | 
**source** | **String** | Extension of the uploaded file, without the dot. | 
**state** | [**models::VerificationFileState**](VerificationFileState.md) |  | 
**upload** | Option<[**models::VerificationFileUpload**](VerificationFileUpload.md)> |  | [optional]
**date_added** | **String** | UTC time at which the file was uploaded. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


