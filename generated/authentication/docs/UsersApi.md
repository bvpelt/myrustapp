# \UsersApi

All URIs are relative to *http://localhost:8080//api/auth/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_all_users**](UsersApi.md#delete_all_users) | **DELETE** /users | Delete all
[**delete_user**](UsersApi.md#delete_user) | **DELETE** /users/{id} | Delete the specified user
[**get_user**](UsersApi.md#get_user) | **GET** /users/{id} | Retrieve the specified user
[**get_users**](UsersApi.md#get_users) | **GET** /users | Retrieve all known users
[**patch_user**](UsersApi.md#patch_user) | **PATCH** /users/{id} | Update the specified user
[**post_user**](UsersApi.md#post_user) | **POST** /users | Create a new user



## delete_all_users

> delete_all_users()
Delete all

Delete all users 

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


## delete_user

> delete_user(id)
Delete the specified user

Delete only the specified user 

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


## get_user

> models::User get_user(id)
Retrieve the specified user

Retrieve only one user with id userId 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |

### Return type

[**models::User**](User.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_users

> models::PagedUsers get_users(page, size, sort)
Retrieve all known users

Retrieve all known users, using paging and sorting 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**page** | **i32** | pagenumber starts on 1 | [required] |[default to 1]
**size** | **i32** | number of elements on each page - minimum    1 - default   25 - maximum: 100  | [required] |[default to 25]
**sort** | Option<[**Vec<String>**](String.md)> | field names to sort on |  |[default to []]

### Return type

[**models::PagedUsers**](PagedUsers.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_user

> models::User patch_user(id, user_body)
Update the specified user

Update only the user specified with userId 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **i64** | The identification of the resource to return | [required] |
**user_body** | Option<[**UserBody**](UserBody.md)> | Request parameters |  |

### Return type

[**models::User**](User.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_user

> models::User post_user(user_body)
Create a new user

Create a new user To determine if an user is new the input is compared on the hash value of: - username - password - email - phone If the hash value already exists in the backend, the user is considered to exist 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**user_body** | Option<[**UserBody**](UserBody.md)> | Request parameters |  |

### Return type

[**models::User**](User.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

