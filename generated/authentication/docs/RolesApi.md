# \RolesApi

All URIs are relative to *http://localhost:8080//api/auth/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_all_roles**](RolesApi.md#delete_all_roles) | **DELETE** /roles | Delete all roles
[**delete_role**](RolesApi.md#delete_role) | **DELETE** /roles/{id} | Delete the specified role
[**get_role**](RolesApi.md#get_role) | **GET** /roles/{id} | Retrieve the specified role
[**get_roles**](RolesApi.md#get_roles) | **GET** /roles | Retrieve all known roles
[**patch_role**](RolesApi.md#patch_role) | **PATCH** /roles/{id} | Update the specified role
[**post_role**](RolesApi.md#post_role) | **POST** /roles | Create a new role



## delete_all_roles

> delete_all_roles()
Delete all roles

Delete all roles 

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


## delete_role

> delete_role(id)
Delete the specified role

Delete only the specified role 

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


## get_role

> models::Role get_role(id)
Retrieve the specified role

Retrieve only one role with id roleId 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |

### Return type

[**models::Role**](Role.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_roles

> models::PagedRoles get_roles(page, size, sort)
Retrieve all known roles

Retrieve all known roles, using paging and sorting 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page** | **i32** | pagenumber starts on 1 | [required] |[default to 1]
**size** | **i32** | number of elements on each page - minimum    1 - default   25 - maximum: 100  | [required] |[default to 25]
**sort** | Option<[**Vec<String>**](String.md)> | field names to sort on |  |[default to []]

### Return type

[**models::PagedRoles**](PagedRoles.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_role

> models::Role patch_role(id, role_body)
Update the specified role

Update only the role specified with roleId 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |
**role_body** | Option<[**RoleBody**](RoleBody.md)> | Request parameters |  |

### Return type

[**models::Role**](Role.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_role

> models::Role post_role(role_body)
Create a new role

Create a new role To determine if an role is new the input is compared on the hash value of: - rolename - description If the hash value already exists in the backend, the role is considered to exist 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**role_body** | Option<[**RoleBody**](RoleBody.md)> | Request parameters |  |

### Return type

[**models::Role**](Role.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

