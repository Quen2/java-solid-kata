use super::MultiFunctionDevice;

pub struct OldPrinter;

impl MultiFunctionDevice for OldPrinter {
    fn print(&self, content: &str) -> String {
        format!("printing: {content}")
    }

    fn scan(&self, _content: &str) -> String {
        panic!("OldPrinter cannot scan")
    }

    fn fax(&self, _content: &str) -> String {
        panic!("OldPrinter cannot fax")
    }
}
