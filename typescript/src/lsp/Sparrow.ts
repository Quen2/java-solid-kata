import { Bird } from "./Bird.js";
import type {Flyable} from "./Flyable.js";

export class Sparrow extends Bird implements Flyable {
  fly(): string {
    return "flap";
  }
}
