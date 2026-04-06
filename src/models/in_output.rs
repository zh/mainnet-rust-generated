use crate::models;
use serde::{Deserialize, Serialize};
use crate::serde_helpers;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct InOutput {
    #[serde(rename = "address", skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(rename = "value", skip_serializing_if = "Option::is_none", default, deserialize_with = "serde_helpers::option_f64_permissive")]
    pub value: Option<f64>,
    #[serde(rename = "token", default, with = "::serde_with::rust::double_option", skip_serializing_if = "Option::is_none")]
    pub token: Option<Option<Box<models::Token>>>,
}

impl InOutput {
    pub fn new() -> InOutput {
        InOutput { address: None, value: None, token: None }
    }
}
