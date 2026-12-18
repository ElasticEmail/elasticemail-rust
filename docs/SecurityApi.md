# \SecurityApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**security_apikeys_by_name_delete**](SecurityApi.md#security_apikeys_by_name_delete) | **DELETE** /security/apikeys/{name} | Delete API Key
[**security_apikeys_by_name_get**](SecurityApi.md#security_apikeys_by_name_get) | **GET** /security/apikeys/{name} | Load API Key
[**security_apikeys_by_name_patch**](SecurityApi.md#security_apikeys_by_name_patch) | **PATCH** /security/apikeys/{name} | Update API Key
[**security_apikeys_get**](SecurityApi.md#security_apikeys_get) | **GET** /security/apikeys | List API Keys
[**security_apikeys_post**](SecurityApi.md#security_apikeys_post) | **POST** /security/apikeys | Add API Key
[**security_smtp_by_name_delete**](SecurityApi.md#security_smtp_by_name_delete) | **DELETE** /security/smtp/{name} | Delete SMTP Credential
[**security_smtp_by_name_get**](SecurityApi.md#security_smtp_by_name_get) | **GET** /security/smtp/{name} | Load SMTP Credential
[**security_smtp_by_name_patch**](SecurityApi.md#security_smtp_by_name_patch) | **PATCH** /security/smtp/{name} | Update SMTP Credential
[**security_smtp_get**](SecurityApi.md#security_smtp_get) | **GET** /security/smtp | List SMTP Credentials
[**security_smtp_post**](SecurityApi.md#security_smtp_post) | **POST** /security/smtp | Add SMTP Credential



## security_apikeys_by_name_delete

> models::Api5Envelope security_apikeys_by_name_delete(name, x_elastic_email_impersonate_as)
Delete API Key

Deletes an API key. Calls made with it are refused from then on, including calls already on their way. A key can only delete a key whose access levels it holds itself; it can delete itself. Required Access Level: ModifyAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the API key. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::Api5Envelope**](Api5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_apikeys_by_name_get

> models::ApiKeyDetailsApi5Envelope security_apikeys_by_name_get(name, x_elastic_email_impersonate_as)
Load API Key

Returns an API key, including whether it has expired. Its token is never included. Required Access Level: ViewAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the API key. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ApiKeyDetailsApi5Envelope**](ApiKeyDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_apikeys_by_name_patch

> models::ApiKeyDetailsApi5Envelope security_apikeys_by_name_patch(name, api_key_changes, x_elastic_email_impersonate_as)
Update API Key

Changes an API key. Only the fields in the body change: a field left out, or sent as null, keeps its current value. AccessLevels (or Preset) and AllowedIpRanges replace the current values as a whole. The token stays the same and is not returned. A key can only change a key whose access levels it holds itself, and only grant levels it holds and that are on the account's plan. Required Access Level: ModifyAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the API key. | [required] |
**api_key_changes** | [**ApiKeyChanges**](ApiKeyChanges.md) | Values to change | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ApiKeyDetailsApi5Envelope**](ApiKeyDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_apikeys_get

> models::ApiKeyDetailsListApi5Envelope security_apikeys_get(x_elastic_email_impersonate_as)
List API Keys

Returns every API key of the account. Tokens are never included. Required Access Level: ViewAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ApiKeyDetailsListApi5Envelope**](ApiKeyDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_apikeys_post

> models::NewApiKeyApi5Envelope security_apikeys_post(api_key_to_add, x_elastic_email_impersonate_as)
Add API Key

Creates an API key and returns its token. The token is returned in this response only and can never be read again, by any operation: store it before doing anything else. If it is lost, delete the key and create a new one. Grant either a list of AccessLevels or a Preset. A key can only grant access levels it holds itself, and only those on the account's plan. To create a key for a sub-account, send the sub-account's email in the X-ElasticEmail-ImpersonateAs header. Required Access Level: ModifyAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**api_key_to_add** | [**ApiKeyToAdd**](ApiKeyToAdd.md) | API key to create | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::NewApiKeyApi5Envelope**](NewApiKeyApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_smtp_by_name_delete

> models::Api5Envelope security_smtp_by_name_delete(name, x_elastic_email_impersonate_as)
Delete SMTP Credential

Deletes an SMTP credential. SMTP logins with it are refused from then on. The key making this call must itself be able to send (SendHttp). Required Access Level: ModifyAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | The SMTP username of the credential. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::Api5Envelope**](Api5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_smtp_by_name_get

> models::SmtpCredentialDetailsApi5Envelope security_smtp_by_name_get(name, x_elastic_email_impersonate_as)
Load SMTP Credential

Returns an SMTP credential, including whether it has expired. Its password is never included. Required Access Level: ViewAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | The SMTP username of the credential. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SmtpCredentialDetailsApi5Envelope**](SmtpCredentialDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_smtp_by_name_patch

> models::SmtpCredentialDetailsApi5Envelope security_smtp_by_name_patch(name, smtp_credential_changes, x_elastic_email_impersonate_as)
Update SMTP Credential

Changes an SMTP credential. Only the fields in the body change: a field left out, or sent as null, keeps its current value. AllowedIpRanges replaces the current ranges as a whole. The password stays the same and is not returned. The key making this call must itself be able to send (SendHttp). Required Access Level: ModifyAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | The SMTP username of the credential. | [required] |
**smtp_credential_changes** | [**SmtpCredentialChanges**](SmtpCredentialChanges.md) | Values to change | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SmtpCredentialDetailsApi5Envelope**](SmtpCredentialDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_smtp_get

> models::SmtpCredentialDetailsListApi5Envelope security_smtp_get(x_elastic_email_impersonate_as)
List SMTP Credentials

Returns every SMTP credential of the account. Passwords are never included. Required Access Level: ViewAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SmtpCredentialDetailsListApi5Envelope**](SmtpCredentialDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## security_smtp_post

> models::NewSmtpCredentialApi5Envelope security_smtp_post(smtp_credential_to_add, x_elastic_email_impersonate_as)
Add SMTP Credential

Creates an SMTP credential and returns its password. The password is returned in this response only and can never be read again, by any operation: store it before doing anything else. If it is lost, delete the credential and create a new one. The credential can only send email over SMTP, using Name as the username; the key making this call must itself be able to send (SendHttp). To create a credential for a sub-account, send the sub-account's email in the X-ElasticEmail-ImpersonateAs header. Required Access Level: ModifyAccessTokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**smtp_credential_to_add** | [**SmtpCredentialToAdd**](SmtpCredentialToAdd.md) | SMTP credential to create | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::NewSmtpCredentialApi5Envelope**](NewSmtpCredentialApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

