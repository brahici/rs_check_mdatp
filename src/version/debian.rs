use regex::Regex;
use ureq;

use crate::version::extractor::Extractor;
use crate::version::utils::select_version;

const MDATP_RE: &str = r#""mdatp_(?P<version>[\d\.]+)[\._]amd64\.deb""#;

pub struct Debian {
    url: String,
    re: Regex,
}

impl Extractor for Debian {
    fn get(&self) -> Result<String, String> {
        match self.extract() {
            Ok(version) => Ok(version),
            Err(error) => Err(error),
        }
    }
}

impl Debian {
    pub fn new(url: String) -> Self {
        let re = Regex::new(MDATP_RE).unwrap();
        Debian { url, re }
    }

    fn extract(&self) -> Result<String, String> {
        match self.fetch() {
            Ok(body) => Ok(select_version(self.get_versions_from_body(body))),
            Err(error) => Err(error),
        }
    }

    fn fetch(&self) -> Result<String, String> {
        match ureq::get(&self.url).call() {
            Err(error) => Err(format!("{}", error)),
            Ok(mut response) => match response.body_mut().read_to_string() {
                Err(_) => Err("fail to parse response".to_string()),
                Ok(body) => Ok(body),
            },
        }
    }

    fn get_versions_from_body(&self, raw: String) -> Vec<String> {
        let mut versions: Vec<String> = vec![];
        for line in raw.as_str().lines() {
            match self.re.captures(line) {
                Some(values) => {
                    versions.push(values["version"].to_string());
                }
                None => {
                    continue;
                }
            }
        }
        versions
    }
}

#[cfg(test)]
mod tests {
    use super::Debian;
    use crate::version::extractor::Extractor;

    #[test]
    fn test_new() {
        let deb = Debian::new(
            "https://packages.microsoft.com/debian/12/prod/pool/main/m/mdatp/".to_string(),
        );
        assert_eq!(
            deb.url,
            "https://packages.microsoft.com/debian/12/prod/pool/main/m/mdatp/".to_string()
        );
    }

    #[test]
    fn test_get_versions_from_empty_body() {
        let deb = Debian::new("url-does-not-matter".to_string());
        assert_eq!(
            deb.get_versions_from_body("".to_string()),
            Vec::<String>::new(),
        );
    }

    #[test]
    fn test_get_versions_from_body() {
        let deb = Debian::new("url-does-not-matter".to_string());
        assert_eq!(
            deb.get_versions_from_body(BODY.to_string()),
            vec!["101.24112.0003", "101.24122.0008", "101.25012.0000"]
        );
    }

    #[test]
    fn test_get() {
        let deb = Debian::new(
            "https://packages.microsoft.com/debian/12/prod/pool/main/m/mdatp/".to_string(),
        );
        let version = deb.get().unwrap();
        // current version can't be this old deprecated one
        assert_ne!(version, "101.98.89");
    }

    const BODY: &str = r#"
    <html>
    <head><title>Index of /debian/12/prod/pool/main/m/mdatp/</title></head>
    <body bgcolor="white">
    <h1>Index of /debian/12/prod/pool/main/m/mdatp/</h1>
    <hr><pre><a href="../">../</a>
    <a href="mdatp_101.24112.0003_amd64.deb">mdatp_101.24112.0003_amd64.deb</a>                                                                      03-Feb-2025 07:31  177.0 MB
    <a href="mdatp_101.24122.0001-dogfood_amd64.deb">mdatp_101.24122.0001-dogfood_amd64.deb</a>                                                              07-Jan-2025 07:09  176.9 MB
    <a href="mdatp_101.24122.0001-insiderfast_amd64.deb">mdatp_101.24122.0001-insiderfast_amd64.deb</a>                                                          23-Jan-2025 09:53  176.9 MB
    <a href="mdatp_101.24122.0008-dogfood_amd64.deb">mdatp_101.24122.0008-dogfood_amd64.deb</a>                                                              27-Jan-2025 04:12  176.9 MB
    <a href="mdatp_101.24122.0008-external_amd64.deb">mdatp_101.24122.0008-external_amd64.deb</a>                                                             05-Feb-2025 08:01  176.9 MB
    <a href="mdatp_101.24122.0008-insiderfast_amd64.deb">mdatp_101.24122.0008-insiderfast_amd64.deb</a>                                                          29-Jan-2025 07:03  176.9 MB
    <a href="mdatp_101.24122.0008_amd64.deb">mdatp_101.24122.0008_amd64.deb</a>                                                                      21-Feb-2025 05:30  176.9 MB
    <a href="mdatp_101.25012.0000-dogfood_amd64.deb">mdatp_101.25012.0000-dogfood_amd64.deb</a>                                                              05-Feb-2025 10:30  172.0 MB
    <a href="mdatp_101.25012.0000-external_amd64.deb">mdatp_101.25012.0000-external_amd64.deb</a>                                                             20-Feb-2025 10:12  172.0 MB
    <a href="mdatp_101.25012.0000-insiderfast_amd64.deb">mdatp_101.25012.0000-insiderfast_amd64.deb</a>                                                          10-Feb-2025 05:35  172.0 MB
    <a href="mdatp_101.25012.0000_amd64.deb">mdatp_101.25012.0000_amd64.deb</a>                                                                      11-Mar-2025 13:57  172.0 MB
    <a href="mdatp_101.25022.0001-dogfood_amd64.deb">mdatp_101.25022.0001-dogfood_amd64.deb</a>                                                              06-Mar-2025 09:55  172.0 MB
    <a href="mdatp_101.25022.0001-dogfood_arm64.deb">mdatp_101.25022.0001-dogfood_arm64.deb</a>                                                              24-Mar-2025 08:36  154.0 MB
    <a href="mdatp_101.25022.0001-insiderfast_amd64.deb">mdatp_101.25022.0001-insiderfast_amd64.deb</a>                                                          18-Mar-2025 10:34  172.0 MB
    <a href="mdatp_101.25022.0001-insiderfast_arm64.deb">mdatp_101.25022.0001-insiderfast_arm64.deb</a>                                                          25-Mar-2025 00:03  154.0 MB
    <a href="mdatp_701.00000.201-dogfood_amd64.deb">mdatp_701.00000.201-dogfood_amd64.deb</a>                                                               16-Sep-2024 08:08  156.6 MB
    <a href="mdatp_701.00000.38-dogfood_amd64.deb">mdatp_701.00000.38-dogfood_amd64.deb</a>                                                                12-Nov-2024 07:40  172.6 MB
    </pre><hr></body>
    </html>
    "#;
}
