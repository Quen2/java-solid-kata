use super::{EmailSender, SmsSender};

pub struct NotificationService;

impl NotificationService {
    pub fn notify_user(&self, channel: &str, message: &str) -> String {
        if channel.eq_ignore_ascii_case("email") {
            EmailSender.send(message)
        } else if channel.eq_ignore_ascii_case("sms") {
            SmsSender.send(message)
        } else {
            message.to_string()
        }
    }
}
