import { Bird } from "./Bird.js";

export class Ostrich extends Bird {
  override fly(): string {
    throw new Error("Ostrich can't fly");
  }
}
