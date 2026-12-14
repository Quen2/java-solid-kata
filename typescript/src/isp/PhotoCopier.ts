import type { MultiFunctionDevice } from "./MultiFunctionDevice.js";

export class PhotoCopier implements MultiFunctionDevice {
  print(content: string): string {
    return "printing: " + content;
  }

  scan(content: string): string {
    return "scanning: " + content;
  }

  fax(content: string): string {
    throw new Error("PhotoCopier cannot fax");
  }
}
