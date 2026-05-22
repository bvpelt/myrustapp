# \LoginApi

All URIs are relative to *http://localhost:8080//api/login/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**post_authenticate**](LoginApi.md#post_authenticate) | **POST** /login/jwt/authenticate | Authenticate a user to get access to the resources
[**post_login**](LoginApi.md#post_login) | **POST** /login/user | Login into the application
[**post_register**](LoginApi.md#post_register) | **POST** /login/jwt/register | Register for the application



## post_authenticate

> models::LoginResponse post_authenticate(login_request)
Authenticate a user to get access to the resources

Authenticate a user and get a token which must be uses to access the resources 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**login_request** | Option<[**LoginRequest**](LoginRequest.md)> | Request parameters |  |

### Return type

[**models::LoginResponse**](LoginResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_login

> models::LoginResponse post_login(login_request)
Login into the application

Login into the application by providing username password. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**login_request** | [**LoginRequest**](LoginRequest.md) | Request parameters | [required] |

### Return type

[**models::LoginResponse**](LoginResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_register

> models::LoginResponse post_register(login_request)
Register for the application

Register for the application by providing username password. A JWT token will be returned an must be used as token for other calls 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**login_request** | Option<[**LoginRequest**](LoginRequest.md)> | Request parameters |  |

### Return type

[**models::LoginResponse**](LoginResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

