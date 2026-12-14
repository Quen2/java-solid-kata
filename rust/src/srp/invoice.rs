use std::fs;

pub struct Invoice {
    customer: String,
    amount: f64,
}

impl Invoice {
    pub fn new(customer: &str, amount: f64) -> Self {
        Self {
            customer: customer.to_string(),
            amount,
        }
    }

    pub fn summary(&self) -> String {
        format!("{} owes {}", self.customer, self.amount)
    }

    pub fn save_to_file(&self, path: &str) {
        fs::write(path, format!("{}\n", self.summary())).expect("unable to write invoice");
    }

    pub fn send_email(&self, to: &str) {
        println!("Email to {}: {}", to, self.summary());
    }
}
