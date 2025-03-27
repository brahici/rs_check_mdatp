use std::fs::{metadata, read_to_string};

use expanduser;
use serde::Deserialize;
use toml;

const DEFAULT_CONFIG_FILE: &str = "~/.config/check_mdatp.toml";

#[derive(Deserialize)]
struct Source {
    repositories: Vec<String>,
}

#[derive(Deserialize)]
struct ReadConfig {
    source: Source,
}

pub struct Config {
    pub source: String,
    debian_repos: Vec<String>,
}

impl Config {
    pub fn new(source: String) -> Result<Self, String> {
        let debian_repos: Vec<String> = vec![];
        let config = Config {
            source,
            debian_repos,
        };
        config.set()
    }

    pub fn debian_repos(&self) -> Vec<&str> {
        self.debian_repos.iter().map(|s| s.as_ref()).collect()
    }

    fn set(mut self) -> Result<Self, String> {
        let raw_config = match read_to_string(&self.source) {
            Ok(content) => content,
            Err(error) => {
                return Err(format!("file error: {}", error));
            }
        };
        match toml::from_str::<ReadConfig>(raw_config.as_str()) {
            Ok(data) => {
                self.debian_repos = data.source.repositories;
            }
            Err(error) => return Err(format!("incorrect file: {}", error)),
        }
        Ok(self)
    }
}

pub fn config_file_from_args(args: Vec<String>) -> Result<String, String> {
    let mut config_file = DEFAULT_CONFIG_FILE.to_string();
    if args.len() >= 2 {
        config_file = args[1].clone();
    }
    if let Ok(expanded) = expanduser::expanduser(config_file.clone()) {
        config_file = expanded.display().to_string();
    }
    if metadata(&config_file).is_ok() {
        return Ok(config_file);
    }
    Err(format!("file does not exist: {}", config_file))
}

#[cfg(test)]
mod test {
    use std::fs;

    use crate::cli::config::DEFAULT_CONFIG_FILE;

    use super::{Config, config_file_from_args};

    #[test]
    fn test_new() {
        let config = Config::new("check_mdatp.toml".to_string()).unwrap();
        assert_eq!(config.source, "check_mdatp.toml");
        assert!(!config.debian_repos.is_empty());

        let last = config.debian_repos.last().unwrap();
        assert_eq!(
            last,
            "https://packages.microsoft.com/debian/12/prod/pool/main/m/mdatp/"
        );
    }

    #[test]
    fn test_config_file_from_args_default() {
        let mut remove_file: bool = false;
        let expanded_default = expanduser::expanduser(DEFAULT_CONFIG_FILE)
            .unwrap()
            .display()
            .to_string();
        if !fs::metadata(&expanded_default).is_ok() {
            fs::copy("check_mdatp.toml", expanded_default.clone()).unwrap();
            remove_file = true;
        }
        let file_name = config_file_from_args(vec![]).unwrap();
        assert_eq!(file_name, expanded_default.clone());
        if remove_file {
            fs::remove_file(expanded_default).unwrap();
        }
    }

    fn make_dummy(test: String) -> String {
        let dummy = format!("/tmp/rs_{}_{}.toml", test, std::process::id());

        if !fs::metadata(&dummy).is_ok() {
            fs::write(&dummy, vec![]).unwrap();
        }
        dummy
    }

    fn clean_dummy(file_name: &str) {
        if let Err(_) = fs::remove_file(file_name) {
            println!("unable to remove {}", file_name);
        }
    }

    #[test]
    fn test_config_file_from_args_dummy() {
        let dummy = make_dummy("test_config_file_from_args_dummy".to_string());

        let file_name =
            config_file_from_args(vec!["bin".to_string(), dummy.clone(), "extra".to_string()])
                .unwrap();
        assert_eq!(file_name, dummy);

        clean_dummy(&dummy);
    }

    #[test]
    fn test_config_file_from_args_extra() {
        let dummy = make_dummy("test_config_file_from_args_extra".to_string());

        let file_name = config_file_from_args(vec![
            "bin".to_string(),
            dummy.to_string(),
            "extra".to_string(),
        ])
        .unwrap();
        assert_eq!(file_name, dummy.to_string());

        clean_dummy(&dummy);
    }
}
