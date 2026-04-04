# \FaucetApi

All URIs are relative to *https://rest-unstable.mainnet.cash*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_addresses**](FaucetApi.md#get_addresses) | **POST** /faucet/get_addresses | Get addresses to return back or donate the testnet bch and tokens 
[**get_testnet_bch**](FaucetApi.md#get_testnet_bch) | **POST** /faucet/get_testnet_bch | Get testnet bch 



## get_addresses

> models::GetAddressesResponse get_addresses()
Get addresses to return back or donate the testnet bch and tokens 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAddressesResponse**](GetAddressesResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_testnet_bch

> models::GetTestnetBchResponse get_testnet_bch(get_testnet_bch_request)
Get testnet bch 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_testnet_bch_request** | [**GetTestnetBchRequest**](GetTestnetBchRequest.md) | Request to bch faucet  | [required] |

### Return type

[**models::GetTestnetBchResponse**](GetTestnetBchResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

