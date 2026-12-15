import { writeFileSync } from "node:fs";
import type { Invoice } from "./Invoice.js";

export class InvoiceFileStorage {
    saveToFile(invoice: Invoice, path: string): void {
        writeFileSync(path, invoice.summary() + "\n");
    }
}