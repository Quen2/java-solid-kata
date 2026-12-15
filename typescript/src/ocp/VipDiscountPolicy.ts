// VipDiscountPolicy.ts
import type { DiscountPolicy } from "./DiscountPolicy.js";

export class VipDiscountPolicy implements DiscountPolicy {
    apply(amount: number): number {
        return amount * 0.2;
    }
}