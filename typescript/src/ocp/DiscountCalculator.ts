import type { DiscountPolicy } from "./DiscountPolicy.js";

export class DiscountCalculator {
  computeDiscount(policy: DiscountPolicy, amount: number): number {
    return policy.apply(amount);
  }
}