// SmsSender.ts
import type { MessageSender } from "./MessageSender.js";

export class SmsSender implements MessageSender {
  send(message: string): string {
    return "sms: " + message;
  }
}