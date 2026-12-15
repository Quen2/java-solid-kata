// PremiumDiscountPolicy.ts
import type { DiscountPolicy } from "./DiscountPolicy.js";

export class PremiumDiscountPolicy implements DiscountPolicy {
    apply(amount: number): number {
        return amount * 0.1;
    }
}