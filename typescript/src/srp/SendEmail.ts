import type { Invoice } from "./Invoice.js";

export class EmailService {
    send(invoice: Invoice, to: string): void {
        console.log(`Email to ${to}: ${invoice.summary()}`);
    }
}