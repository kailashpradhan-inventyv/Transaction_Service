use crate::utils::common::Message;

pub fn check_status() -> Message<String> {
    Message { code: 2000, message_key: "Successfully Executed".to_string(), data: "Transaction Service API Working Fine.".to_string() }
}
