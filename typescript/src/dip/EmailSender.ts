// EmailSender.ts
import type { MessageSender } from "./MessageSender.js";

export class EmailSender implements MessageSender {
  send(message: string): string {
    return "email: " + message;
  }
}