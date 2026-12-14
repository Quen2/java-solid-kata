import { writeFileSync } from "node:fs";

export class Invoice {
  constructor(
    private readonly customer: string,
    private readonly amount: number,
  ) {}

  summary(): string {
    return `${this.customer} owes ${this.amount}`;
  }

  saveToFile(path: string): void {
    writeFileSync(path, this.summary() + "\n");
  }

  sendEmail(to: string): void {
    console.log(`Email to ${to}: ${this.summary()}`);
  }
}
