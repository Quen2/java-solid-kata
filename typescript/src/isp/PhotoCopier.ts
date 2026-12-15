// PhotoCopier.ts
import type { Printer } from "./Printer.js";
import type { Scanner } from "./Scanner.js";

export class PhotoCopier implements Printer, Scanner {
  print(content: string): string {
    return "printing: " + content;
  }

  scan(content: string): string {
    return "scanning: " + content;
  }
}