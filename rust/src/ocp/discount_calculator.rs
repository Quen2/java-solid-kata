pub struct DiscountCalculator;

impl DiscountCalculator {
    pub fn compute_discount(&self, customer_type: &str, amount: f64) -> f64 {
        match customer_type.to_uppercase().as_str() {
            "STANDARD" => 0.0,
            "PREMIUM" => amount * 0.10,
            "VIP" => amount * 0.20,
            _ => 0.0,
        }
    }
}
