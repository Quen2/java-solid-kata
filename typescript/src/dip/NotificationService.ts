import type { MessageSender } from "./MessageSender.js";

export class NotificationService {
  constructor(private readonly sender: MessageSender) {}

  notify(message: string): string {
    return this.sender.send(message);
  }
}