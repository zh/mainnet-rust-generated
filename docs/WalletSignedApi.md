# \WalletSignedApi

All URIs are relative to *https://rest-unstable.mainnet.cash*

Method | HTTP request | Description
------------- | ------------- | -------------
[**signed_message_sign**](WalletSignedApi.md#signed_message_sign) | **POST** /wallet/signed/sign | Returns the message signature
[**signed_message_verify**](WalletSignedApi.md#signed_message_verify) | **POST** /wallet/signed/verify | Returns a boolean indicating whether message was valid for a given address



## signed_message_sign

> models::SignedMessageResponse signed_message_sign(create_signed_message_request)
Returns the message signature

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_signed_message_request** | Option<[**CreateSignedMessageRequest**](CreateSignedMessageRequest.md)> | Sign a message  |  |

### Return type

[**models::SignedMessageResponse**](SignedMessageResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## signed_message_verify

> models::VerifySignedMessageResponse signed_message_verify(verify_signed_message_request)
Returns a boolean indicating whether message was valid for a given address

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**verify_signed_message_request** | Option<[**VerifySignedMessageRequest**](VerifySignedMessageRequest.md)> | Sign a message  |  |

### Return type

[**models::VerifySignedMessageResponse**](VerifySignedMessageResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

