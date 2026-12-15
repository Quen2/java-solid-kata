import type { EmailService } from "./SendEmail.js";
import type { Invoice } from "./Invoice.js";
import type { InvoiceFileStorage } from "./SaveToFile.js";

export class InvoiceProcessor {
    constructor(
        private readonly storage: InvoiceFileStorage,
        private readonly emailService: EmailService,
    ) {}

    process(invoice: Invoice, path: string, to: string): void {
        this.storage.saveToFile(invoice, path);
        this.emailService.send(invoice, to);
    }
}