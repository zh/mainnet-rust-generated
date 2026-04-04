# BcmrBuildAuthChainRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**network** | Option<**Network**> | network type (enum: mainnet, testnet, regtest) | [optional]
**transaction_hash** | **String** | Hex encoded transaction hash to lookup | 
**resolve_base** | Option<**bool**> | boolean flag to indicate that autchain building should resolve and verify elements back to base or be stopped at this exact chain element | [optional][default to false]
**follow_to_head** | Option<**bool**> | Boolean flag to indicate that autchain building should progress to head (most recent registry version) or be stopped at this exact chain element  | [optional][default to true]
**raw_tx** | Option<[**models::ElectrumRawTransaction**](ElectrumRawTransaction.md)> |  | [optional]
**history_cache** | Option<[**Vec<models::TransactionHistoryItem>**](TransactionHistoryItem.md)> | cached address history to be reused if authchain building proceeds with the same address, spares a flurry of Fulcrum calls | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


