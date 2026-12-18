# \EmailsApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**emails_by_messageid_view_get**](EmailsApi.md#emails_by_messageid_view_get) | **GET** /emails/{messageId}/view | View Email
[**emails_by_transactionid_status_get**](EmailsApi.md#emails_by_transactionid_status_get) | **GET** /emails/{transactionId}/status | Get Send Status
[**emails_merge_file_post**](EmailsApi.md#emails_merge_file_post) | **POST** /emails/merge-file | Send Email To A CSV File
[**emails_post**](EmailsApi.md#emails_post) | **POST** /emails | Send Bulk Email
[**emails_transactional_post**](EmailsApi.md#emails_transactional_post) | **POST** /emails/transactional | Send Transactional Email
[**emails_transactional_with_attachments_post**](EmailsApi.md#emails_transactional_with_attachments_post) | **POST** /emails/transactional/with-attachments | Send Transactional Email With Attachments
[**emails_with_attachments_post**](EmailsApi.md#emails_with_attachments_post) | **POST** /emails/with-attachments | Send Bulk Email With Attachments



## emails_by_messageid_view_get

> models::EmailMessageApi5Envelope emails_by_messageid_view_get(message_id, x_elastic_email_impersonate_as)
View Email

Returns one sent email: its content, the files it carried and what happened to it. The content of older emails is no longer kept. Required Access Level: ViewReports

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**message_id** | **String** | The email's message id, as a single-recipient send or the status operation returns it. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailMessageApi5Envelope**](EmailMessageApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## emails_by_transactionid_status_get

> models::EmailTransactionStatusApi5Envelope emails_by_transactionid_status_get(transaction_id, include_recipients, include_message_ids, x_elastic_email_impersonate_as)
Get Send Status

Says what has happened to a send: how far it has got, how many emails were delivered, and which recipients were not delivered and why. While the send is still going, the response's poll says when to ask again. Required Access Level: ViewReports

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**transaction_id** | **String** | The TransactionId the send returned. | [required] |
**include_recipients** | Option<**bool**> | Whether to list the addresses behind each count. |  |[default to false]
**include_message_ids** | Option<**bool**> | Whether to list the message id of every email in the send. |  |[default to false]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailTransactionStatusApi5Envelope**](EmailTransactionStatusApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## emails_merge_file_post

> models::EmailSendResultApi5Envelope emails_merge_file_post(message, files, idempotency_key, x_elastic_email_impersonate_as)
Send Email To A CSV File

Sends the email separately to each recipient listed in a CSV file sent with the request, each copy merged with the fields of the recipient's row. The CSV is the 'files' part whose file name the message gives as MergeFileName; any other files are attached. The response says the send was accepted; follow its poll to learn whether it was delivered. Send the request as multipart/form-data, not JSON: first a 'message' part holding the JSON metadata, then one 'files' part per file, carrying the file's raw bytes rather than base64. Required Access Level: SendHttp

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**message** | [**models::MergeFileEmail**](MergeFileEmail.md) |  | [required] |
**files** | [**Vec<std::path::PathBuf>**](Std__path__PathBuf.md) | The CSV of recipients, then any files to attach, one part per file, each with a file name. | [required] |
**idempotency_key** | Option<**String**> | Makes a retry of this request safe. A repeated request with the same key and the same body gets the stored response of the first one and is not executed again. Generate a new key, e.g. a UUID v4, for each request and reuse it only to retry that request. Keys are scoped to the account and kept for 24 hours after the first request. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailSendResultApi5Envelope**](EmailSendResultApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## emails_post

> models::EmailSendResultApi5Envelope emails_post(bulk_email, idempotency_key, x_elastic_email_impersonate_as)
Send Bulk Email

Sends the email separately to each recipient, each copy merged with that recipient's fields. The response says the send was accepted; follow its poll to learn whether it was delivered. To attach files sent with the request, use /emails/with-attachments, which takes the same message as multipart/form-data. Required Access Level: SendHttp

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bulk_email** | [**BulkEmail**](BulkEmail.md) | The email to send. | [required] |
**idempotency_key** | Option<**String**> | Makes a retry of this request safe. A repeated request with the same key and the same body gets the stored response of the first one and is not executed again. Generate a new key, e.g. a UUID v4, for each request and reuse it only to retry that request. Keys are scoped to the account and kept for 24 hours after the first request. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailSendResultApi5Envelope**](EmailSendResultApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## emails_transactional_post

> models::EmailSendResultApi5Envelope emails_transactional_post(transactional_email, idempotency_key, x_elastic_email_impersonate_as)
Send Transactional Email

Sends one email to a few recipients who all see one another. The response says the send was accepted; follow its poll to learn whether it was delivered. To attach files sent with the request, use the operation at /emails/transactional/with-attachments, which takes the same message as multipart/form-data. Required Access Level: SendHttp

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**transactional_email** | [**TransactionalEmail**](TransactionalEmail.md) | The email to send. | [required] |
**idempotency_key** | Option<**String**> | Makes a retry of this request safe. A repeated request with the same key and the same body gets the stored response of the first one and is not executed again. Generate a new key, e.g. a UUID v4, for each request and reuse it only to retry that request. Keys are scoped to the account and kept for 24 hours after the first request. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailSendResultApi5Envelope**](EmailSendResultApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## emails_transactional_with_attachments_post

> models::EmailSendResultApi5Envelope emails_transactional_with_attachments_post(message, attachments, idempotency_key, x_elastic_email_impersonate_as)
Send Transactional Email With Attachments

Sends one email to a few recipients who all see one another, with files attached. The response says the send was accepted; follow its poll to learn whether it was delivered. Without files to send, use /emails/transactional, which takes the same message as JSON. Send the request as multipart/form-data, not JSON: first a 'message' part holding the JSON metadata, then one 'attachments' part per file, carrying the file's raw bytes rather than base64. Required Access Level: SendHttp

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**message** | [**models::TransactionalEmail**](TransactionalEmail.md) |  | [required] |
**attachments** | [**Vec<std::path::PathBuf>**](Std__path__PathBuf.md) | The files to attach, one part per file, each with a file name. | [required] |
**idempotency_key** | Option<**String**> | Makes a retry of this request safe. A repeated request with the same key and the same body gets the stored response of the first one and is not executed again. Generate a new key, e.g. a UUID v4, for each request and reuse it only to retry that request. Keys are scoped to the account and kept for 24 hours after the first request. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailSendResultApi5Envelope**](EmailSendResultApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## emails_with_attachments_post

> models::EmailSendResultApi5Envelope emails_with_attachments_post(message, attachments, idempotency_key, x_elastic_email_impersonate_as)
Send Bulk Email With Attachments

Sends the email separately to each recipient, each copy merged with that recipient's fields, with files attached. The response says the send was accepted; follow its poll to learn whether it was delivered. Without files to send, use /emails, which takes the same message as JSON. Send the request as multipart/form-data, not JSON: first a 'message' part holding the JSON metadata, then one 'attachments' part per file, carrying the file's raw bytes rather than base64. Required Access Level: SendHttp

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**message** | [**models::BulkEmail**](BulkEmail.md) |  | [required] |
**attachments** | [**Vec<std::path::PathBuf>**](Std__path__PathBuf.md) | The files to attach, one part per file, each with a file name. | [required] |
**idempotency_key** | Option<**String**> | Makes a retry of this request safe. A repeated request with the same key and the same body gets the stored response of the first one and is not executed again. Generate a new key, e.g. a UUID v4, for each request and reuse it only to retry that request. Keys are scoped to the account and kept for 24 hours after the first request. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EmailSendResultApi5Envelope**](EmailSendResultApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

