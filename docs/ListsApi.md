# \ListsApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**lists_by_listname_contacts_all_post**](ListsApi.md#lists_by_listname_contacts_all_post) | **POST** /lists/{listName}/contacts/all | Add All Contacts to List
[**lists_by_listname_contacts_by_rule_post**](ListsApi.md#lists_by_listname_contacts_by_rule_post) | **POST** /lists/{listName}/contacts/by-rule | Add Contacts to List by Rule
[**lists_by_listname_contacts_get**](ListsApi.md#lists_by_listname_contacts_get) | **GET** /lists/{listName}/contacts | List Contacts in List
[**lists_by_listname_contacts_post**](ListsApi.md#lists_by_listname_contacts_post) | **POST** /lists/{listName}/contacts | Add Contacts to List
[**lists_by_listname_contacts_remove_all_post**](ListsApi.md#lists_by_listname_contacts_remove_all_post) | **POST** /lists/{listName}/contacts/remove/all | Remove All Contacts from List
[**lists_by_listname_contacts_remove_by_rule_post**](ListsApi.md#lists_by_listname_contacts_remove_by_rule_post) | **POST** /lists/{listName}/contacts/remove/by-rule | Remove Contacts from List by Rule
[**lists_by_listname_contacts_remove_post**](ListsApi.md#lists_by_listname_contacts_remove_post) | **POST** /lists/{listName}/contacts/remove | Remove Contacts from List
[**lists_by_listname_delete**](ListsApi.md#lists_by_listname_delete) | **DELETE** /lists/{listName} | Delete List
[**lists_by_listname_get**](ListsApi.md#lists_by_listname_get) | **GET** /lists/{listName} | Get List
[**lists_by_listname_patch**](ListsApi.md#lists_by_listname_patch) | **PATCH** /lists/{listName} | Update List
[**lists_get**](ListsApi.md#lists_get) | **GET** /lists | List Lists
[**lists_post**](ListsApi.md#lists_post) | **POST** /lists | Add List



## lists_by_listname_contacts_all_post

> models::ListDetailsApi5Envelope lists_by_listname_contacts_all_post(list_name, x_elastic_email_impersonate_as)
Add All Contacts to List

Adds every contact on the account to the list, in the background. Contacts that join start the list's on-add campaigns and automations. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsApi5Envelope**](ListDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_contacts_by_rule_post

> models::ListDetailsApi5Envelope lists_by_listname_contacts_by_rule_post(list_name, list_contact_rule, x_elastic_email_impersonate_as)
Add Contacts to List by Rule

Adds the contacts that match a rule to the list, in the background. The rule needs at least one complete condition; to add every contact, use the operation for all contacts. Contacts that join start the list's on-add campaigns and automations. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**list_contact_rule** | [**ListContactRule**](ListContactRule.md) | The rule that selects the contacts to add. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsApi5Envelope**](ListDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_contacts_get

> models::ContactDetailsListApi5Envelope lists_by_listname_contacts_get(list_name, limit, offset, x_elastic_email_impersonate_as)
List Contacts in List

Returns the list's contacts, newest first. Pages reach 100,000 contacts deep (offset + limit); export the contacts to read further. Required Access Level: ViewContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**limit** | Option<**i32**> | How many contacts to return. |  |[default to 50]
**offset** | Option<**i32**> | How many contacts to skip. offset + limit can be at most 100,000. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ContactDetailsListApi5Envelope**](ContactDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_contacts_post

> models::ListContactChangesApi5Envelope lists_by_listname_contacts_post(list_name, list_contact_emails, x_elastic_email_impersonate_as)
Add Contacts to List

Adds existing contacts to the list by address, up to 1,000, and returns once they are on it. The response says, for each address, whether its contact was added, was already on the list, or does not exist. Contacts that join start the list's on-add campaigns and automations, which run in the background. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**list_contact_emails** | [**ListContactEmails**](ListContactEmails.md) | Addresses of the contacts to add. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListContactChangesApi5Envelope**](ListContactChangesApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_contacts_remove_all_post

> models::ListDetailsApi5Envelope lists_by_listname_contacts_remove_all_post(list_name, x_elastic_email_impersonate_as)
Remove All Contacts from List

Removes every contact from the list, in the background, and keeps the list. The contacts are not deleted. A removed contact comes back only when it is added again. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsApi5Envelope**](ListDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_contacts_remove_by_rule_post

> models::ListDetailsApi5Envelope lists_by_listname_contacts_remove_by_rule_post(list_name, list_contact_rule, x_elastic_email_impersonate_as)
Remove Contacts from List by Rule

Removes the list's contacts that match a rule, in the background. The contacts are not deleted. The rule needs at least one complete condition; to empty the list, use the operation that removes all contacts. A removed contact comes back only when it is added again. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**list_contact_rule** | [**ListContactRule**](ListContactRule.md) | The rule that selects the contacts to remove. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsApi5Envelope**](ListDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_contacts_remove_post

> models::ListContactChangesApi5Envelope lists_by_listname_contacts_remove_post(list_name, list_contact_emails, x_elastic_email_impersonate_as)
Remove Contacts from List

Removes contacts from the list by address, up to 1,000, and returns once they are off it. The contacts are not deleted. The response says, for each address, whether its contact was removed, was not on the list, or does not exist. A removed contact comes back only when it is added again. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**list_contact_emails** | [**ListContactEmails**](ListContactEmails.md) | Addresses of the contacts to remove. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListContactChangesApi5Envelope**](ListContactChangesApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_delete

> models::Api5Envelope lists_by_listname_delete(list_name, x_elastic_email_impersonate_as)
Delete List

Permanently deletes a list. Its contacts are not deleted. A list that a campaign, segment, sign-up form, landing page or paid product uses is not deleted; the refusal names what uses it. Automations that use the list are marked invalid, so they stop, even when the delete is then refused or fails. An API key without access to automations cannot delete a list that one uses. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::Api5Envelope**](Api5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_get

> models::ListDetailsApi5Envelope lists_by_listname_get(list_name, x_elastic_email_impersonate_as)
Get List

Returns one list. Required Access Level: ViewContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact list name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsApi5Envelope**](ListDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_by_listname_patch

> models::ListDetailsApi5Envelope lists_by_listname_patch(list_name, list_changes, x_elastic_email_impersonate_as)
Update List

Renames a list or changes whether its recipients can leave only this list. Only the fields in the body change: a field left out, or sent as null, keeps its current value. Campaigns and automations that use the list follow a rename. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_name** | **String** | Exact current list name. | [required] |
**list_changes** | [**ListChanges**](ListChanges.md) | Values to change. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsApi5Envelope**](ListDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_get

> models::ListDetailsListApi5Envelope lists_get(limit, offset, x_elastic_email_impersonate_as)
List Lists

Returns the account's lists, oldest first. An account without marketing features lists none. Required Access Level: ViewContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> | How many lists to return. |  |[default to 50]
**offset** | Option<**i32**> | How many lists to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListDetailsListApi5Envelope**](ListDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## lists_post

> models::ListContactChangesApi5Envelope lists_post(list_to_add, x_elastic_email_impersonate_as)
Add List

Creates a list, empty or with existing contacts given by address. The response says, for each address given, whether its contact was added or the account has no contact with it. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_to_add** | [**ListToAdd**](ListToAdd.md) | The list to create. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::ListContactChangesApi5Envelope**](ListContactChangesApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

