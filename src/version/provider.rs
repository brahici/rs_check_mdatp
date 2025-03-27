use crate::version::extractor::Extractor;

pub const DEFAULT_VERSION: &str = "0.0.0";

pub struct VersionProvider {
    value: String,
    extract_fn: Box<dyn Extractor>,
}

impl VersionProvider {
    pub fn new(extract_fn: Box<dyn Extractor>) -> Self {
        Self {
            value: DEFAULT_VERSION.into(),
            extract_fn,
        }
    }

    pub fn retrieve(&mut self) -> Result<String, String> {
        match self.extract_fn.get() {
            Ok(v) => {
                self.value = v.clone();
                Ok(v)
            }
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::extractor::Extractor;

    struct MockExtractor {}
    impl Extractor for MockExtractor {
        fn get(&self) -> Result<String, String> {
            Ok("2.0.0".into())
        }
    }

    #[test]
    fn test_new() {
        let provider = VersionProvider::new(Box::new(MockExtractor {}));
        assert_eq!(provider.value, "0.0.0");
    }

    #[test]
    fn test_set() {
        let mut provider = VersionProvider::new(Box::new(MockExtractor {}));
        assert_eq!(provider.retrieve().unwrap(), "2.0.0".to_string());
        assert_eq!(provider.value, "2.0.0");
    }
}
