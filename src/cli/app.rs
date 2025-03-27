use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, spawn};

use crate::version::debian::Debian;
use crate::version::pacman::Pacman;
use crate::version::provider::{DEFAULT_VERSION, VersionProvider};
use crate::version::utils::select_version;

pub struct App<'a> {
    debian_repos: Vec<&'a str>,
}

impl<'a> App<'a> {
    pub fn new(debian_repos: Vec<&'a str>) -> Self {
        Self { debian_repos }
    }

    pub fn run(&'a self) {
        let found_versions: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec![]));
        let mut handlers: Vec<JoinHandle<()>> = vec![];

        for url in &self.debian_repos {
            let url = url.to_string();
            handlers.push(spawn({
                println!("[{}]", url,);
                let thread_local_clone = Arc::clone(&found_versions);
                move || {
                    let deb = Debian::new(url.clone());
                    let mut debian_provider = VersionProvider::new(Box::new(deb));

                    match debian_provider.retrieve() {
                        Ok(version) => {
                            let mut versions = thread_local_clone.lock().unwrap();
                            versions.push(version);
                        }
                        Err(e) => println!("{} error: {}\x1b[?25h", url, e),
                    }
                }
            }));
        }

        for h in handlers {
            let _ = h.join();
        }

        let remote = select_version(found_versions.lock().unwrap().to_vec());
        println!("* latest available    : {}", remote);

        let pacman = Pacman::new("mdatp-bin".into());
        let mut pacman_provider = VersionProvider::new(Box::new(pacman));

        let mut local: String = DEFAULT_VERSION.to_string();
        match pacman_provider.retrieve() {
            Ok(found) => {
                local = found;
                println!("* installed           : {}\x1b[?25h", local);
            }
            Err(e) => println!("error: {}\x1b[?25h", e),
        };

        if select_version(vec![remote, local.clone()]) != local {
            println!("\x1b[31mplease update your mdatp package\x1b[39m");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::App;

    #[test]
    fn test_new() {
        let app = App::new(vec![]);
        assert!(app.debian_repos.is_empty());
    }
}
