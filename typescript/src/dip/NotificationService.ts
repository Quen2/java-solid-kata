import { EmailSender } from "./EmailSender.js";
import { SmsSender } from "./SmsSender.js";

export class NotificationService {
  notifyUser(channel: string, message: string): string {
    if (channel.toLowerCase() === "email") {
      return new EmailSender().send(message);
    } else if (channel.toLowerCase() === "sms") {
      return new SmsSender().send(message);
    }
    return message;
  }
}
