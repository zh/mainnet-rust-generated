# \UtilApi

All URIs are relative to *https://rest-unstable.mainnet.cash*

Method | HTTP request | Description
------------- | ------------- | -------------
[**convert**](UtilApi.md#convert) | **POST** /util/convert | convert between units
[**exchange_rate**](UtilApi.md#exchange_rate) | **POST** /util/exchange_rate | convert between units
[**get_addrs_by_xpub_key**](UtilApi.md#get_addrs_by_xpub_key) | **POST** /util/get_addrs_by_xpubkey | Derive heristic determined addresses from an extended public key, per BIP32
[**get_xpub_key_info**](UtilApi.md#get_xpub_key_info) | **POST** /util/get_xpubkey_info | Decode information about an extended public key, per BIP32



## convert

> models::ConvertResponse convert(convert_request)
convert between units

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**convert_request** | Option<[**ConvertRequest**](ConvertRequest.md)> |  |  |

### Return type

[**models::ConvertResponse**](ConvertResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## exchange_rate

> models::ExchangeRate200Response exchange_rate(exchange_rate_request)
convert between units

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**exchange_rate_request** | Option<[**ExchangeRateRequest**](ExchangeRateRequest.md)> |  |  |

### Return type

[**models::ExchangeRate200Response**](exchangeRate_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_addrs_by_xpub_key

> Vec<models::GetAddrsByXpubKeyResponseInner> get_addrs_by_xpub_key(get_addrs_by_xpub_key_request)
Derive heristic determined addresses from an extended public key, per BIP32

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_addrs_by_xpub_key_request** | Option<[**GetAddrsByXpubKeyRequest**](GetAddrsByXpubKeyRequest.md)> |  |  |

### Return type

[**Vec<models::GetAddrsByXpubKeyResponseInner>**](getAddrsByXpubKeyResponse_inner.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_xpub_key_info

> models::GetXpubKeyInfoResponse get_xpub_key_info(get_xpub_key_info_request)
Decode information about an extended public key, per BIP32

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_xpub_key_info_request** | [**GetXpubKeyInfoRequest**](GetXpubKeyInfoRequest.md) | Decode information about an extended public key, per BIP32 | [required] |

### Return type

[**models::GetXpubKeyInfoResponse**](getXpubKeyInfoResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

