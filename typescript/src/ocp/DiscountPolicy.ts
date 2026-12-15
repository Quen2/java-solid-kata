export interface DiscountPolicy {
    apply(amount: number): number;
}