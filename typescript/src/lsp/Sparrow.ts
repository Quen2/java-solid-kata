import { Bird } from "./Bird.js";

export class Sparrow extends Bird {
  override fly(): string {
    return "flap";
  }
}
