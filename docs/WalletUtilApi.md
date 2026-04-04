# \WalletUtilApi

All URIs are relative to *https://rest-unstable.mainnet.cash*

Method | HTTP request | Description
------------- | ------------- | -------------
[**util_decode_transaction**](WalletUtilApi.md#util_decode_transaction) | **POST** /wallet/util/decode_transaction | Decode a bitcoin transaction. Accepts both transaction hash or raw transaction in hex format.
[**util_get_raw_transaction**](WalletUtilApi.md#util_get_raw_transaction) | **POST** /wallet/util/get_raw_transaction | Get bitcoin raw transaction



## util_decode_transaction

> models::ElectrumRawTransaction util_decode_transaction(util_decode_transaction_request)
Decode a bitcoin transaction. Accepts both transaction hash or raw transaction in hex format.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**util_decode_transaction_request** | [**UtilDecodeTransactionRequest**](UtilDecodeTransactionRequest.md) | Request to decode a transaction  | [required] |

### Return type

[**models::ElectrumRawTransaction**](ElectrumRawTransaction.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## util_get_raw_transaction

> models::UtilGetRawTransaction200Response util_get_raw_transaction(util_get_raw_transaction_request)
Get bitcoin raw transaction

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**util_get_raw_transaction_request** | [**UtilGetRawTransactionRequest**](UtilGetRawTransactionRequest.md) | Request to get raw transaction  | [required] |

### Return type

[**models::UtilGetRawTransaction200Response**](utilGetRawTransaction_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

