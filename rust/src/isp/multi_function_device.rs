pub trait MultiFunctionDevice {
    fn print(&self, content: &str) -> String;
    fn scan(&self, content: &str) -> String;
    fn fax(&self, content: &str) -> String;
}
