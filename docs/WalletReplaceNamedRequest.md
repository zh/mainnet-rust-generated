# WalletReplaceNamedRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**network** | Option<**Network**> | network type (enum: mainnet, testnet, regtest) | [optional]
**r#type** | Option<**Type**> | Wallet type, either a mnemonic seed single address wallet, a simple private key (wif) or a *Hierarchical Deterministic wallet determined from a seed (not yet implemented)* . (enum: wif, hd, seed, watch, privkey) | [optional]
**name** | Option<**String**> | User friendly wallet alias | [optional]
**wallet_id** | Option<**String**> | The walletId of the source of funds to spend from. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


