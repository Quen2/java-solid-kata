use super::Bird;

pub struct Sparrow;

impl Bird for Sparrow {
    fn fly(&self) -> String {
        "flap".to_string()
    }
}
