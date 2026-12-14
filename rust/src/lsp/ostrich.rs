use super::Bird;

pub struct Ostrich;

impl Bird for Ostrich {
    fn fly(&self) -> String {
        panic!("Ostrich can't fly")
    }
}
