export class DiscountCalculator {
  computeDiscount(customerType: string | null, amount: number): number {
    if (customerType == null) return 0.0;
    switch (customerType.toUpperCase()) {
      case "STANDARD":
        return 0.0;
      case "PREMIUM":
        return amount * 0.1;
      case "VIP":
        return amount * 0.2;
      default:
        return 0.0;
    }
  }
}
