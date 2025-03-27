mod cli;
mod version;

use std::env;

use crate::cli::app::App;
use crate::cli::config::{Config, config_file_from_args};

fn end_with_error(error: String) {
    println!("error [{}]\x1b[?25h", error);
    std::process::exit(1);
}

fn main() {
    println!("\x1b[?25l\x1b[1m### check mdatp version ###\x1b[22m");

    match config_file_from_args(env::args().collect()) {
        Ok(config_file) => {
            println!("[configuration={}]", config_file);
            match Config::new(config_file) {
                Ok(conf) => {
                    App::new(conf.debian_repos()).run();
                }
                Err(error) => {
                    end_with_error(error);
                }
            }
        }
        Err(error) => {
            end_with_error(error);
        }
    }
}
