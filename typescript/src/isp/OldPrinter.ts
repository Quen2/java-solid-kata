// OldPrinter.ts
import type { Printer } from "./Printer.js";

export class OldPrinter implements Printer {
  print(content: string): string {
    return "printing: " + content;
  }
}