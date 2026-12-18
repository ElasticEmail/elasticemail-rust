# \FilesApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**files_by_name_delete**](FilesApi.md#files_by_name_delete) | **DELETE** /files/{name} | Delete File
[**files_by_name_get**](FilesApi.md#files_by_name_get) | **GET** /files/{name} | Download File
[**files_by_name_info_get**](FilesApi.md#files_by_name_info_get) | **GET** /files/{name}/info | Load File Details
[**files_get**](FilesApi.md#files_get) | **GET** /files | List Files
[**files_post**](FilesApi.md#files_post) | **POST** /files | Upload File



## files_by_name_delete

> models::Api5Envelope files_by_name_delete(name, x_elastic_email_impersonate_as)
Delete File

Permanently deletes all of the account's files with the given name, including any historical duplicates. Required Access Level: ModifyFiles

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the files to delete. Every file with this name on the account is removed. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::Api5Envelope**](Api5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## files_by_name_get

> std::path::PathBuf files_by_name_get(name, x_elastic_email_impersonate_as)
Download File

Downloads the file bytes. Errors are returned as problem responses instead of file content. Required Access Level: ViewFiles

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the file to download. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**std::path::PathBuf**](std::path::PathBuf.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/*, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## files_by_name_info_get

> models::StoredFileApi5Envelope files_by_name_info_get(name, x_elastic_email_impersonate_as)
Load File Details

Returns metadata for a file owned by the account. Required Access Level: ViewFiles

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the file. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::StoredFileApi5Envelope**](StoredFileApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## files_get

> models::StoredFileListApi5Envelope files_get(limit, offset, x_elastic_email_impersonate_as)
List Files

Returns a page of files owned by the account, ordered by creation ID ascending. Required Access Level: ViewFiles

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> | Maximum number of files to return. |  |[default to 50]
**offset** | Option<**i32**> | Number of files to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::StoredFileListApi5Envelope**](StoredFileListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## files_post

> models::StoredFileApi5Envelope files_post(body, content_disposition, expires_after_days, x_elastic_email_impersonate_as)
Upload File

Uploads one file sent as the raw request body, with its name in Content-Disposition. Send the file's raw bytes as the whole body, not JSON or multipart, with the file's own Content-Type (such as application/pdf, or application/octet-stream) and its name in a Content-Disposition header; give the operation's other values as query parameters. A file that is itself JSON goes as application/octet-stream, since a JSON body is taken for a mistake, such as base64 in JSON. Required Access Level: ModifyFiles

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**body** | **std::path::PathBuf** | Send the file's raw bytes as the whole body, not JSON or multipart, with the file's own Content-Type (such as application/pdf, or application/octet-stream) and its name in a Content-Disposition header; give the operation's other values as query parameters. A file that is itself JSON goes as application/octet-stream, since a JSON body is taken for a mistake, such as base64 in JSON. File sent as the whole body, with its name in Content-Disposition. | [required] |
**content_disposition** | Option<**String**> | The file's name, as attachment; filename=\"name.ext\" (or filename*= for a non-ASCII name). |  |
**expires_after_days** | Option<**i32**> | Days to retain the file; defaults to 35. A value of zero or less means no expiry. |  |[default to 35]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::StoredFileApi5Envelope**](StoredFileApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/octet-stream
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

