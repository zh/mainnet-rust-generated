# \WalletApi

All URIs are relative to *https://rest-unstable.mainnet.cash*

Method | HTTP request | Description
------------- | ------------- | -------------
[**balance**](WalletApi.md#balance) | **POST** /wallet/balance | Get total balance for wallet
[**create_wallet**](WalletApi.md#create_wallet) | **POST** /wallet/create | create a new wallet
[**deposit_address**](WalletApi.md#deposit_address) | **POST** /wallet/deposit_address | Get a deposit address in cash address format
[**encode_transaction**](WalletApi.md#encode_transaction) | **POST** /wallet/encode_transaction | Encode and sign a transaction given a list of sendRequests, options and estimate fees
[**get_all_nft_token_balances**](WalletApi.md#get_all_nft_token_balances) | **POST** /wallet/get_all_nft_token_balances | Get non-fungible token balance
[**get_all_token_balances**](WalletApi.md#get_all_token_balances) | **POST** /wallet/get_all_token_balances | Get non-fungible token balance
[**get_history**](WalletApi.md#get_history) | **POST** /wallet/get_history | Get a list of transactions related to a wallet
[**get_nft_token_balance**](WalletApi.md#get_nft_token_balance) | **POST** /wallet/get_nft_token_balance | Get non-fungible token balance
[**get_token_balance**](WalletApi.md#get_token_balance) | **POST** /wallet/get_token_balance | Get fungible token balance
[**get_token_utxos**](WalletApi.md#get_token_utxos) | **POST** /wallet/get_token_utxos | Get token utxos
[**info**](WalletApi.md#info) | **POST** /wallet/info | Get information about a wallet
[**max_amount_to_send**](WalletApi.md#max_amount_to_send) | **POST** /wallet/max_amount_to_send | Get maximum spendable amount
[**named_exists**](WalletApi.md#named_exists) | **POST** /wallet/named_exists | Check if a named wallet already exists
[**replace_named**](WalletApi.md#replace_named) | **POST** /wallet/replace_named | Replace (recover) named wallet with a new walletId. If wallet with a provided name does not exist yet, it will be creted with a `walletId` supplied If wallet exists it will be overwritten without exception 
[**send**](WalletApi.md#send) | **POST** /wallet/send | Send some amount to a given address
[**send_max**](WalletApi.md#send_max) | **POST** /wallet/send_max | Send all available funds to a given address
[**submit_transaction**](WalletApi.md#submit_transaction) | **POST** /wallet/submit_transaction | submit an encoded and signed transaction to the network
[**token_burn**](WalletApi.md#token_burn) | **POST** /wallet/token_burn | Perform an explicit token burn
[**token_deposit_address**](WalletApi.md#token_deposit_address) | **POST** /wallet/token_deposit_address | Get a token aware deposit address in cash address format
[**token_genesis**](WalletApi.md#token_genesis) | **POST** /wallet/token_genesis | Create new token category
[**token_mint**](WalletApi.md#token_mint) | **POST** /wallet/token_mint | Mint new non-fungible tokens
[**utxos**](WalletApi.md#utxos) | **POST** /wallet/utxo | Get detailed information about unspent outputs (utxos)
[**xpubkeys**](WalletApi.md#xpubkeys) | **POST** /wallet/xpubkeys | A set of xpubkeys and paths for the wallet.



## balance

> models::BalanceResponse balance(balance_request)
Get total balance for wallet

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**balance_request** | [**BalanceRequest**](BalanceRequest.md) | Request for a wallet balance  | [required] |

### Return type

[**models::BalanceResponse**](BalanceResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_wallet

> models::WalletResponse create_wallet(wallet_request)
create a new wallet

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**wallet_request** | [**WalletRequest**](WalletRequest.md) | Request a new random wallet | [required] |

### Return type

[**models::WalletResponse**](WalletResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## deposit_address

> models::DepositAddressResponse deposit_address(serialized_wallet)
Get a deposit address in cash address format

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**serialized_wallet** | [**SerializedWallet**](SerializedWallet.md) | Request for a deposit address given a wallet  | [required] |

### Return type

[**models::DepositAddressResponse**](DepositAddressResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## encode_transaction

> models::EncodeTransactionResponse encode_transaction(encode_transaction_request)
Encode and sign a transaction given a list of sendRequests, options and estimate fees

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**encode_transaction_request** | [**EncodeTransactionRequest**](EncodeTransactionRequest.md) | encode a transaction | [required] |

### Return type

[**models::EncodeTransactionResponse**](EncodeTransactionResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_nft_token_balances

> std::collections::HashMap<String, f64> get_all_nft_token_balances(get_all_token_balances_request)
Get non-fungible token balance

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_all_token_balances_request** | [**GetAllTokenBalancesRequest**](GetAllTokenBalancesRequest.md) | Gets all non-fungible token (NFT) balances in this wallet  | [required] |

### Return type

**std::collections::HashMap<String, f64>**

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_all_token_balances

> std::collections::HashMap<String, f64> get_all_token_balances(get_all_token_balances_request)
Get non-fungible token balance

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_all_token_balances_request** | [**GetAllTokenBalancesRequest**](GetAllTokenBalancesRequest.md) | Gets all fungible token balances in this wallet  | [required] |

### Return type

**std::collections::HashMap<String, f64>**

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_history

> Vec<models::TransactionHistoryItem> get_history(history_request)
Get a list of transactions related to a wallet

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**history_request** | [**HistoryRequest**](HistoryRequest.md) | Gets transaction history of this wallet with most data decoded and ready to present to user   Note: balance calculations are valid only if querying to the blockchain tip (`toHeight` === -1, `count` === -1)   Note: this method is heavy on network calls, if invoked in browser use of cache is advised, @see `Config.UseLocalStorageCache`   Note: this method tries to recreate the history tab view of Electron Cash wallet, however, it may not be 100% accurate if the tnransaction value changes are the same in the same block (ordering)  | [required] |

### Return type

[**Vec<models::TransactionHistoryItem>**](TransactionHistoryItem.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_nft_token_balance

> models::GetNftTokenBalance200Response get_nft_token_balance(get_token_balance_request)
Get non-fungible token balance

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_token_balance_request** | [**GetTokenBalanceRequest**](GetTokenBalanceRequest.md) | Gets non-fungible token (NFT) balance for a particular category disregards fungible token balances for fungible token balance see @ref getTokenBalance  | [required] |

### Return type

[**models::GetNftTokenBalance200Response**](getNftTokenBalance_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_token_balance

> models::GetTokenBalance200Response get_token_balance(get_token_balance_request)
Get fungible token balance

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_token_balance_request** | [**GetTokenBalanceRequest**](GetTokenBalanceRequest.md) | Gets fungible token balance for NFT token balance see @ref getNftTokenBalance  | [required] |

### Return type

[**models::GetTokenBalance200Response**](getTokenBalance_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_token_utxos

> Vec<models::Utxo> get_token_utxos(get_token_utxos_request)
Get token utxos

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**get_token_utxos_request** | [**GetTokenUtxosRequest**](GetTokenUtxosRequest.md) | Get unspent token outputs for the wallet will return utxos only for the specified token if `category` provided  | [required] |

### Return type

[**Vec<models::Utxo>**](Utxo.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## info

> models::WalletInfo info(serialized_wallet)
Get information about a wallet

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**serialized_wallet** | [**SerializedWallet**](SerializedWallet.md) | The wallet to request information about, in serialized form.  | [required] |

### Return type

[**models::WalletInfo**](WalletInfo.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## max_amount_to_send

> models::BalanceResponse max_amount_to_send(max_amount_to_send_request)
Get maximum spendable amount

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**max_amount_to_send_request** | [**MaxAmountToSendRequest**](MaxAmountToSendRequest.md) | get amount that will be spend with a spend max request. If a unit type is specified, a numeric value will be returned. | [required] |

### Return type

[**models::BalanceResponse**](BalanceResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## named_exists

> models::WalletNamedExistsResponse named_exists(wallet_named_exists_request)
Check if a named wallet already exists

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**wallet_named_exists_request** | [**WalletNamedExistsRequest**](WalletNamedExistsRequest.md) | Request parameters | [required] |

### Return type

[**models::WalletNamedExistsResponse**](WalletNamedExistsResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## replace_named

> models::WalletReplaceNamedResponse replace_named(wallet_replace_named_request)
Replace (recover) named wallet with a new walletId. If wallet with a provided name does not exist yet, it will be creted with a `walletId` supplied If wallet exists it will be overwritten without exception 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**wallet_replace_named_request** | [**WalletReplaceNamedRequest**](WalletReplaceNamedRequest.md) | Request parameters | [required] |

### Return type

[**models::WalletReplaceNamedResponse**](WalletReplaceNamedResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## send

> models::SendResponse send(send_request)
Send some amount to a given address

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**send_request** | [**SendRequest**](SendRequest.md) | place a send request | [required] |

### Return type

[**models::SendResponse**](SendResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## send_max

> models::SendMaxResponse send_max(send_max_request)
Send all available funds to a given address

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**send_max_request** | [**SendMaxRequest**](SendMaxRequest.md) | Request to send all available funds to a given address | [required] |

### Return type

[**models::SendMaxResponse**](SendMaxResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## submit_transaction

> models::SubmitTransactionResponse submit_transaction(submit_transaction_request)
submit an encoded and signed transaction to the network

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**submit_transaction_request** | [**SubmitTransactionRequest**](SubmitTransactionRequest.md) | submit an encoded and signed transaction to the network | [required] |

### Return type

[**models::SubmitTransactionResponse**](SubmitTransactionResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## token_burn

> models::SendResponse token_burn(token_burn_request)
Perform an explicit token burn

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**token_burn_request** | [**TokenBurnRequest**](TokenBurnRequest.md) | Perform an explicit token burning by spending a token utxo to an OP_RETURN Behaves differently for fungible and non-fungible tokens:  * NFTs are always \"destroyed\"  * FTs' amount is reduced by the amount specified, if 0 FT amount is left and no NFT present, the token is \"destroyed\" Refer to spec https://github.com/bitjson/cashtokens  | [required] |

### Return type

[**models::SendResponse**](SendResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## token_deposit_address

> models::DepositAddressResponse token_deposit_address(serialized_wallet)
Get a token aware deposit address in cash address format

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**serialized_wallet** | [**SerializedWallet**](SerializedWallet.md) | Request for a token aware deposit address given a wallet  | [required] |

### Return type

[**models::DepositAddressResponse**](DepositAddressResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## token_genesis

> models::SendResponse token_genesis(token_genesis_request)
Create new token category

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**token_genesis_request** | [**TokenGenesisRequest**](TokenGenesisRequest.md) | Create new cashtoken, both funglible and/or non-fungible (NFT) Refer to spec https://github.com/bitjson/cashtokens Newly created token identifier can be found in `categories` field.  | [required] |

### Return type

[**models::SendResponse**](SendResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## token_mint

> models::SendResponse token_mint(token_mint_request)
Mint new non-fungible tokens

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**token_mint_request** | [**TokenMintRequest**](TokenMintRequest.md) | Mint new NFT cashtokens using an existing minting token Refer to spec https://github.com/bitjson/cashtokens Newly minted tokens will retain the parent's category.  | [required] |

### Return type

[**models::SendResponse**](SendResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## utxos

> Vec<models::Utxo> utxos(serialized_wallet)
Get detailed information about unspent outputs (utxos)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**serialized_wallet** | [**SerializedWallet**](SerializedWallet.md) | Request detailed list of unspent transaction outputs  | [required] |

### Return type

[**Vec<models::Utxo>**](Utxo.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## xpubkeys

> models::XPubKeyResponse xpubkeys(x_pub_key_request)
A set of xpubkeys and paths for the wallet.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_pub_key_request** | [**XPubKeyRequest**](XPubKeyRequest.md) | x  | [required] |

### Return type

[**models::XPubKeyResponse**](XPubKeyResponse.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

