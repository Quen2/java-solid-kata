use super::MultiFunctionDevice;

pub struct PhotoCopier;

impl MultiFunctionDevice for PhotoCopier {
    fn print(&self, content: &str) -> String {
        format!("printing: {content}")
    }

    fn scan(&self, content: &str) -> String {
        format!("scanning: {content}")
    }

    fn fax(&self, _content: &str) -> String {
        panic!("PhotoCopier cannot fax")
    }
}
