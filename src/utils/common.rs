use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Message<T> {
    pub code: u16,
    #[serde(rename = "messageKey")]
    pub message_key: String,
    pub data: T,
}