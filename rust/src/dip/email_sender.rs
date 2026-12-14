pub struct EmailSender;

impl EmailSender {
    pub fn send(&self, message: &str) -> String {
        format!("email: {message}")
    }
}
