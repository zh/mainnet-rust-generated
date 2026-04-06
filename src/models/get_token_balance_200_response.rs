use crate::models;
use serde::{Deserialize, Serialize};
use crate::serde_helpers;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct GetTokenBalance200Response {
    #[serde(rename = "balance", skip_serializing_if = "Option::is_none", default, deserialize_with = "serde_helpers::option_f64_permissive")]
    pub balance: Option<f64>,
}

impl GetTokenBalance200Response {
    pub fn new() -> GetTokenBalance200Response {
        GetTokenBalance200Response { balance: None }
    }
}
