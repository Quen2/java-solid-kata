pub struct SmsSender;

impl SmsSender {
    pub fn send(&self, message: &str) -> String {
        format!("sms: {message}")
    }
}
