# \WalletBcmrApi

All URIs are relative to *https://rest-unstable.mainnet.cash*

Method | HTTP request | Description
------------- | ------------- | -------------
[**bcmr_add_metadata_registry_auth_chain**](WalletBcmrApi.md#bcmr_add_metadata_registry_auth_chain) | **POST** /wallet/bcmr/add_registry_authchain | Add BCMR metadata registry from autchain, returning the built chain
[**bcmr_add_registry**](WalletBcmrApi.md#bcmr_add_registry) | **POST** /wallet/bcmr/add_registry | Add BCMR registry from parameter
[**bcmr_add_registry_from_uri**](WalletBcmrApi.md#bcmr_add_registry_from_uri) | **POST** /wallet/bcmr/add_registry_from_uri | Reset tracked BCMR registries
[**bcmr_build_auth_chain**](WalletBcmrApi.md#bcmr_build_auth_chain) | **POST** /wallet/bcmr/build_authchain | Build a BCMR authchain
[**bcmr_get_registries**](WalletBcmrApi.md#bcmr_get_registries) | **POST** /wallet/bcmr/get_registries | Get tracked BCMR registries
[**bcmr_get_token_info**](WalletBcmrApi.md#bcmr_get_token_info) | **POST** /wallet/bcmr/get_token_info | Get token info
[**bcmr_reset_registries**](WalletBcmrApi.md#bcmr_reset_registries) | **POST** /wallet/bcmr/reset_registries | Reset tracked BCMR registries



## bcmr_add_metadata_registry_auth_chain

> Vec<models::AuthChainElement> bcmr_add_metadata_registry_auth_chain(bcmr_add_metadata_registry_auth_chain_request)
Add BCMR metadata registry from autchain, returning the built chain

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bcmr_add_metadata_registry_auth_chain_request** | [**BcmrAddMetadataRegistryAuthChainRequest**](BcmrAddMetadataRegistryAuthChainRequest.md) | Add BCMR metadata registry by resolving an authchain, allowing for token info lookup  | [required] |

### Return type

[**Vec<models::AuthChainElement>**](AuthChainElement.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bcmr_add_registry

> serde_json::Value bcmr_add_registry(request_body)
Add BCMR registry from parameter

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**request_body** | [**std::collections::HashMap<String, serde_json::Value>**](SerdeJson__Value.md) | Add a BCMR registry to the list of tracked, allowing for token info lookup  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bcmr_add_registry_from_uri

> serde_json::Value bcmr_add_registry_from_uri(bcmr_add_registry_from_uri_request)
Reset tracked BCMR registries

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bcmr_add_registry_from_uri_request** | [**BcmrAddRegistryFromUriRequest**](BcmrAddRegistryFromUriRequest.md) | Add a BCMR registry from remote URI to the list of tracked, allowing for token info lookup  | [required] |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bcmr_build_auth_chain

> Vec<models::AuthChainElement> bcmr_build_auth_chain(bcmr_build_auth_chain_request)
Build a BCMR authchain

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bcmr_build_auth_chain_request** | [**BcmrBuildAuthChainRequest**](BcmrBuildAuthChainRequest.md) | Build an authchain - Zeroth-Descendant Transaction Chain, refer to https://github.com/bitjson/chip-bcmr#zeroth-descendant-transaction-chains The authchain in this implementation is specific to resolve to a valid metadata registy  | [required] |

### Return type

[**Vec<models::AuthChainElement>**](AuthChainElement.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bcmr_get_registries

> Vec<std::collections::HashMap<String, serde_json::Value>> bcmr_get_registries(request_body)
Get tracked BCMR registries

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**request_body** | Option<[**std::collections::HashMap<String, serde_json::Value>**](SerdeJson__Value.md)> | Get tracked BCMR registries.  |  |

### Return type

[**Vec<std::collections::HashMap<String, serde_json::Value>>**](std::collections::HashMap.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bcmr_get_token_info

> models::BcmrGetTokenInfo200Response bcmr_get_token_info(bcmr_get_token_info_request)
Get token info

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**bcmr_get_token_info_request** | [**BcmrGetTokenInfoRequest**](BcmrGetTokenInfoRequest.md) | Return the token info (the identity snapshot as per BCMR spec)  | [required] |

### Return type

[**models::BcmrGetTokenInfo200Response**](bcmrGetTokenInfo_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## bcmr_reset_registries

> serde_json::Value bcmr_reset_registries(body)
Reset tracked BCMR registries

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**body** | Option<**serde_json::Value**> | Reset tracked BCMR registries, dropping all token info.  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

