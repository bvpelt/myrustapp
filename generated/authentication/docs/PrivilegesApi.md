# \PrivilegesApi

All URIs are relative to *http://localhost:8080//api/auth/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_all_privileges**](PrivilegesApi.md#delete_all_privileges) | **DELETE** /privileges | Delete all privileges
[**delete_privilege**](PrivilegesApi.md#delete_privilege) | **DELETE** /privileges/{id} | Delete the specified privilege
[**get_privilege**](PrivilegesApi.md#get_privilege) | **GET** /privileges/{id} | Retrieve the specified privilege
[**get_privileges**](PrivilegesApi.md#get_privileges) | **GET** /privileges | Retrieve all known privileges
[**patch_privilege**](PrivilegesApi.md#patch_privilege) | **PATCH** /privileges/{id} | Update the specified privilege
[**post_privileges**](PrivilegesApi.md#post_privileges) | **POST** /privileges | Create a new privilege



## delete_all_privileges

> delete_all_privileges()
Delete all privileges

Delete all privileges 

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_privilege

> delete_privilege(id)
Delete the specified privilege

Delete only the specified privilege 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_privilege

> models::Privilege get_privilege(id)
Retrieve the specified privilege

Retrieve only one privilege with id privilegeId 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |

### Return type

[**models::Privilege**](Privilege.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_privileges

> models::PagedPrivileges get_privileges(page, size, sort)
Retrieve all known privileges

Retrieve all known privileges, using paging and sorting 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page** | **i32** | pagenumber starts on 1 | [required] |[default to 1]
**size** | **i32** | number of elements on each page - minimum    1 - default   25 - maximum: 100  | [required] |[default to 25]
**sort** | Option<[**Vec<String>**](String.md)> | field names to sort on |  |[default to []]

### Return type

[**models::PagedPrivileges**](PagedPrivileges.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_privilege

> models::Privilege patch_privilege(id, privilege_body)
Update the specified privilege

Update only the privilege specified with privilegeId 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |
**privilege_body** | Option<[**PrivilegeBody**](PrivilegeBody.md)> | Request parameters |  |

### Return type

[**models::Privilege**](Privilege.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_privileges

> models::Privilege post_privileges(privilege_body)
Create a new privilege

Create a new privileges To determine if an privileges is new the input is compared on the hash value of: - name         If the hash value already exists in the backend, the role is considered to exist 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**privilege_body** | Option<[**PrivilegeBody**](PrivilegeBody.md)> | Request parameters |  |

### Return type

[**models::Privilege**](Privilege.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

