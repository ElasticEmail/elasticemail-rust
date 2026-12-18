# \VerificationsApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**verifications_by_email_delete**](VerificationsApi.md#verifications_by_email_delete) | **DELETE** /verifications/{email} | Delete Email Verification
[**verifications_by_email_get**](VerificationsApi.md#verifications_by_email_get) | **GET** /verifications/{email} | Get Email Verification
[**verifications_by_email_post**](VerificationsApi.md#verifications_by_email_post) | **POST** /verifications/{email} | Verify Email
[**verifications_files_by_id_delete**](VerificationsApi.md#verifications_files_by_id_delete) | **DELETE** /verifications/files/{id} | Delete Verification File
[**verifications_files_by_id_download_get**](VerificationsApi.md#verifications_files_by_id_download_get) | **GET** /verifications/files/{id}/download | Get Verification File Download
[**verifications_files_by_id_get**](VerificationsApi.md#verifications_files_by_id_get) | **GET** /verifications/files/{id} | Get Verification File
[**verifications_files_by_id_results_get**](VerificationsApi.md#verifications_files_by_id_results_get) | **GET** /verifications/files/{id}/results | List Verification File Results
[**verifications_files_by_id_start_post**](VerificationsApi.md#verifications_files_by_id_start_post) | **POST** /verifications/files/{id}/start | Start Verification File
[**verifications_files_get**](VerificationsApi.md#verifications_files_get) | **GET** /verifications/files | List Verification Files
[**verifications_files_post**](VerificationsApi.md#verifications_files_post) | **POST** /verifications/files | Upload Verification File
[**verifications_get**](VerificationsApi.md#verifications_get) | **GET** /verifications | List Email Verifications



## verifications_by_email_delete

> models::EmailVerificationApi5Envelope verifications_by_email_delete(email, x_elastic_email_impersonate_as)
Delete Email Verification

Permanently deletes the recorded result for one email address. Required Access Level: VerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**email** | **String** | Email address whose result to delete. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailVerificationApi5Envelope**](EmailVerificationApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_by_email_get

> models::EmailVerificationApi5Envelope verifications_by_email_get(email, x_elastic_email_impersonate_as)
Get Email Verification

Returns the recorded result for one email address. Required Access Level: ViewVerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**email** | **String** | Email address whose result to return. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailVerificationApi5Envelope**](EmailVerificationApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_by_email_post

> models::EmailVerificationApi5Envelope verifications_by_email_post(email, x_elastic_email_impersonate_as)
Verify Email

Verifies one email address immediately and records its result for later retrieval. Required Access Level: VerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**email** | **String** | Email address to verify. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailVerificationApi5Envelope**](EmailVerificationApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_by_id_delete

> models::VerificationFileApi5Envelope verifications_files_by_id_delete(id, x_elastic_email_impersonate_as)
Delete Verification File

Permanently deletes an uploaded verification file and its results. Required Access Level: VerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | Verification file identifier. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::VerificationFileApi5Envelope**](VerificationFileApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_by_id_download_get

> models::VerificationFileDownloadApi5Envelope verifications_files_by_id_download_get(id, x_elastic_email_impersonate_as)
Get Verification File Download

Returns the direct ZIP download URL for a completed verification file. This preserves the v5 JSON envelope while the result itself stays binary. Required Access Level: ViewVerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | Completed verification file identifier. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::VerificationFileDownloadApi5Envelope**](VerificationFileDownloadApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_by_id_get

> models::VerificationFileApi5Envelope verifications_files_by_id_get(id, x_elastic_email_impersonate_as)
Get Verification File

Returns a verification file's state. While it is processing, follow poll; when complete, follow the results or download step. Required Access Level: ViewVerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | Verification file identifier. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::VerificationFileApi5Envelope**](VerificationFileApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_by_id_results_get

> models::EmailVerificationListApi5Envelope verifications_files_by_id_results_get(id, limit, offset, x_elastic_email_impersonate_as)
List Verification File Results

Returns a page of verified addresses from a completed verification file. When the file is still processing, follow poll on the empty page. Required Access Level: ViewVerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | Verification file identifier. | [required] |
**limit** | Option<**i32**> | Maximum number of result rows to return. |  |[default to 50]
**offset** | Option<**i32**> | Number of result rows to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailVerificationListApi5Envelope**](EmailVerificationListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_by_id_start_post

> models::VerificationFileStartApi5Envelope verifications_files_by_id_start_post(id, x_elastic_email_impersonate_as)
Start Verification File

Starts asynchronous verification of an uploaded file. This consumes verification credits; follow poll until the file completes. Required Access Level: VerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **String** | Verification file identifier. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::VerificationFileStartApi5Envelope**](VerificationFileStartApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_get

> models::VerificationFileListApi5Envelope verifications_files_get(limit, offset, x_elastic_email_impersonate_as)
List Verification Files

Returns a page of uploaded verification files. Follow the page.next operation when page.has_more is true. Required Access Level: ViewVerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> | Maximum number of files to return. |  |[default to 50]
**offset** | Option<**i32**> | Number of files to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::VerificationFileListApi5Envelope**](VerificationFileListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_files_post

> models::VerificationFileApi5Envelope verifications_files_post(body, content_disposition, x_elastic_email_impersonate_as)
Upload Verification File

Uploads a CSV file with an email or e-mail column. Send the file's raw bytes as the whole request body, then follow the start step. Send the file's raw bytes as the whole body, not JSON or multipart, with the file's own Content-Type (such as application/pdf, or application/octet-stream) and its name in a Content-Disposition header; give the operation's other values as query parameters. A file that is itself JSON goes as application/octet-stream, since a JSON body is taken for a mistake, such as base64 in JSON. Required Access Level: VerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**body** | **std::path::PathBuf** | Send the file's raw bytes as the whole body, not JSON or multipart, with the file's own Content-Type (such as application/pdf, or application/octet-stream) and its name in a Content-Disposition header; give the operation's other values as query parameters. A file that is itself JSON goes as application/octet-stream, since a JSON body is taken for a mistake, such as base64 in JSON. CSV file sent as the raw request body. | [required] |
**content_disposition** | Option<**String**> | The file's name, as attachment; filename=\"name.ext\" (or filename*= for a non-ASCII name). |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::VerificationFileApi5Envelope**](VerificationFileApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/octet-stream
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verifications_get

> models::EmailVerificationListApi5Envelope verifications_get(limit, offset, x_elastic_email_impersonate_as)
List Email Verifications

Returns a page of the account's recorded single-email verification results. Required Access Level: ViewVerifyEmails

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> | Maximum number of results to return. |  |[default to 50]
**offset** | Option<**i32**> | Number of results to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailVerificationListApi5Envelope**](EmailVerificationListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

