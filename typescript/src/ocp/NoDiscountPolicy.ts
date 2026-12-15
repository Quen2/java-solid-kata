import type { DiscountPolicy } from "./DiscountPolicy.js";

/** Standard customers, and the default for any customer without a specific policy. */
export class NoDiscountPolicy implements DiscountPolicy {
    apply(amount: number): number {
        return 0.0;
    }
}