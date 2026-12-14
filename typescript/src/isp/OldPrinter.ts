import type { MultiFunctionDevice } from "./MultiFunctionDevice.js";

export class OldPrinter implements MultiFunctionDevice {
  print(content: string): string {
    return "printing: " + content;
  }

  scan(content: string): string {
    throw new Error("OldPrinter cannot scan");
  }

  fax(content: string): string {
    throw new Error("OldPrinter cannot fax");
  }
}
