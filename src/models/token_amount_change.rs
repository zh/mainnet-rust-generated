use crate::models;
use serde::{Deserialize, Serialize};
use crate::serde_helpers;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct TokenAmountChange {
    #[serde(rename = "category", skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(rename = "amount", skip_serializing_if = "Option::is_none", default, deserialize_with = "serde_helpers::option_f64_permissive")]
    pub amount: Option<f64>,
    #[serde(rename = "nftAmount", skip_serializing_if = "Option::is_none", default, deserialize_with = "serde_helpers::option_f64_permissive")]
    pub nft_amount: Option<f64>,
}

impl TokenAmountChange {
    pub fn new() -> TokenAmountChange {
        TokenAmountChange { category: None, amount: None, nft_amount: None }
    }
}
