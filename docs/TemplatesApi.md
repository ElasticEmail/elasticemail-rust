# \TemplatesApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**templates_by_templatename_delete**](TemplatesApi.md#templates_by_templatename_delete) | **DELETE** /templates/{templateName} | Delete Template
[**templates_by_templatename_get**](TemplatesApi.md#templates_by_templatename_get) | **GET** /templates/{templateName} | Get Template
[**templates_by_templatename_put**](TemplatesApi.md#templates_by_templatename_put) | **PUT** /templates/{templateName} | Update Template
[**templates_categories_list_get**](TemplatesApi.md#templates_categories_list_get) | **GET** /templates/categories/list | List Templates by Category
[**templates_get**](TemplatesApi.md#templates_get) | **GET** /templates | List Templates
[**templates_post**](TemplatesApi.md#templates_post) | **POST** /templates | Add Template



## templates_by_templatename_delete

> models::Api5Envelope templates_by_templatename_delete(template_name, x_elastic_email_impersonate_as)
Delete Template

Permanently deletes one template that is not used by a campaign that is sending or scheduled, or by an automation that has not been deleted. Required Access Level: ModifyTemplates

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_name** | **String** | Exact template name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::Api5Envelope**](Api5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## templates_by_templatename_get

> models::TemplateDetailsApi5Envelope templates_by_templatename_get(template_name, x_elastic_email_impersonate_as)
Get Template

Returns the complete definition of one template on this account. Required Access Level: ViewTemplates

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_name** | **String** | Exact template name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::TemplateDetailsApi5Envelope**](TemplateDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## templates_by_templatename_put

> models::TemplateDetailsApi5Envelope templates_by_templatename_put(template_name, template_to_save, x_elastic_email_impersonate_as)
Update Template

Replaces an existing template. This is a full, destructive replacement: fields left out of the request are cleared. The body Name may change the template name. Required Access Level: ModifyTemplates

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_name** | **String** | Exact current template name. | [required] |
**template_to_save** | [**TemplateToSave**](TemplateToSave.md) | Complete replacement definition. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::TemplateDetailsApi5Envelope**](TemplateDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## templates_categories_list_get

> models::TemplateCategoryItemListApi5Envelope templates_categories_list_get(category, template_types, limit, offset, x_elastic_email_impersonate_as)
List Templates by Category

Lists account templates, gallery templates and campaign drafts by category. Results are ordered by creation date descending, then account and template identifiers for ties. The combined offset and limit must not exceed 100,000. Gallery and campaign draft entries are summaries and may not be readable through the account template operation. Required Access Level: ViewTemplates

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**category** | [**Vec<models::TemplateListCategory>**](Models__TemplateListCategory.md) | One or more categories to include. | [required] |
**template_types** | Option<[**Vec<models::TemplateType>**](Models__TemplateType.md)> | Editor types to include. Omit for all supported email template types. |  |
**limit** | Option<**i32**> | How many templates to return. |  |[default to 50]
**offset** | Option<**i32**> | How many templates to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::TemplateCategoryItemListApi5Envelope**](TemplateCategoryItemListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## templates_get

> models::TemplateDetailsListApi5Envelope templates_get(scope_type, template_types, limit, offset, x_elastic_email_impersonate_as)
List Templates

Returns templates in the requested scopes and optional editor types. Without scopes, returns both Personal and Global templates. The response contains summary data; read one template to receive its body. Required Access Level: ViewTemplates

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**scope_type** | Option<[**Vec<models::TemplateScope>**](Models__TemplateScope.md)> | Scopes to include. Omit to include both Personal and Global. |  |
**template_types** | Option<[**Vec<models::TemplateType>**](Models__TemplateType.md)> | Editor types to include. Omit to include RawHTML, DragDropEditor and TemplateEditor. |  |
**limit** | Option<**i32**> | How many templates to return. |  |[default to 50]
**offset** | Option<**i32**> | How many templates to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::TemplateDetailsListApi5Envelope**](TemplateDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## templates_post

> models::TemplateDetailsApi5Envelope templates_post(template_to_save, x_elastic_email_impersonate_as)
Add Template

Creates a new email template and returns its complete definition. Required Access Level: ModifyTemplates

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**template_to_save** | [**TemplateToSave**](TemplateToSave.md) | Template definition to create. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::TemplateDetailsApi5Envelope**](TemplateDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

