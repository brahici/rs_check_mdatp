pub trait Extractor {
    fn get(&self) -> Result<String, String>;
}
