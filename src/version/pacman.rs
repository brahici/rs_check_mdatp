use std::process::Command;

use crate::version::extractor::Extractor;

pub struct Pacman {
    package: String,
}

impl Extractor for Pacman {
    fn get(&self) -> Result<String, String> {
        match self.exec() {
            Ok(output) => self.extract(output),
            Err(_) => Err("can not execute pacman".into()),
        }
    }
}

impl Pacman {
    pub fn new(package: String) -> Self {
        Pacman { package }
    }

    fn exec(&self) -> Result<String, String> {
        let mut cmd = Command::new("pacman");
        let res = cmd.arg("-Qi").arg(self.package.as_str()).output();
        match res {
            Ok(output) => {
                // there must be a better way to do this
                match str::from_utf8(&output.stdout) {
                    Ok(v) => Ok(v.into()),
                    Err(e) => Err(e.to_string()),
                }
            }
            Err(e) => Err(e.to_string()),
        }
    }

    fn extract(&self, raw: String) -> Result<String, String> {
        for line in raw.as_str().lines() {
            if line.starts_with("Version") {
                let version = line.split(" : ").collect::<Vec<&str>>()[1].trim();
                let mut version_parts = version.split("-").collect::<Vec<&str>>();
                if version_parts.len() > 1 {
                    version_parts.pop();
                }
                return Ok(version_parts.join("-"));
            }
        }
        Err("can get version from pacman".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SAMPLE: &str = "Name            : check_mdatp
Version         : 0.1.0-1
Description     : A tool to check whether local version is up-to-date";

    #[test]
    fn test_new() {
        let pacman = Pacman::new("pacman".into());
        assert_eq!(pacman.package, "pacman");
    }

    #[test]
    fn test_extract() {
        let pacman = Pacman::new("check_mdatp".into());
        let got = pacman.extract(SAMPLE.into()).unwrap();
        assert_eq!(got, "0.1.0");
    }

    #[test]
    fn test_get() {
        let pacman = Pacman::new("pacman".into());
        let got = pacman.get();
        /*
        not the best check ever, but I assume that a broad majority
        of arch users kept this file as pacman configuration.
        */
        if fs::exists("/etc/pacman.conf").unwrap() {
            // actual pacman version can't be 1.0.0 as of writing.
            assert_ne!(got.unwrap(), "1.0.0");
        } else {
            assert_eq!(got.unwrap_err(), "can not execute pacman");
        }
    }
}
