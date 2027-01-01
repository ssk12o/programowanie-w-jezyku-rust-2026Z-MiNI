use std::{env, error::Error, fs, process};

struct MiniGrepConfig {
    query: String,
    file_path: String,
    ignore_case: bool,
}

#[allow(unused_parens, dead_code)]
impl MiniGrepConfig {
    fn new(args: &[String]) -> MiniGrepConfig {
        if (args.len() < 3) {
            panic!("not enaouh arguments to run MiniGrepConfig");
        }
        let query = args[1].clone();
        let file_path = args[2].clone();

        let ignore_case = if (args.len() < 4) {
            env::var("IGNORE_CASE").is_ok()
        } else {
            args[3].contains("y")
        };

        MiniGrepConfig {
            query,
            file_path,
            ignore_case,
        }
    }
    fn build(args: &[String]) -> Result<MiniGrepConfig, &str> {
        if (args.len() < 3) {
            return Err("not enough args");
        }
        let query = args[1].clone();
        let file_path = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(MiniGrepConfig {
            query,
            file_path,
            ignore_case,
        })
    }
    fn build_v2(mut args: impl Iterator<Item = String>) -> Result<MiniGrepConfig, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didnt get query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didnt get file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(MiniGrepConfig {
            query,
            file_path,
            ignore_case,
        })
    }
}

fn run_mini_grep(config: MiniGrepConfig) -> Result<(), Box<dyn Error>> {
    let file_contents = fs::read_to_string(config.file_path)?;
    //.expect("Should have been to read this file");

    // println!("Contents of the file:\n{file_contents}");

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &file_contents)
    } else {
        search(&config.query, &file_contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}
use minigrep::search;
use minigrep::search_case_insensitive;

fn main() {
    // let args: Vec<String> = env::args().collect();
    // let config = MiniGrepConfig::build(&args).unwrap_or_else(|err| {
    //     eprintln!("Problems parsing arguments: {err}");
    //     process::exit(1);
    // });

    let config = MiniGrepConfig::build_v2(env::args()).unwrap_or_else(|e| {
        eprintln!("Problem parsing arguments {}", e);
        process::exit(1)
    });

    println!("Searching for {} in {}", config.query, config.file_path);

    if let Err(e) = run_mini_grep(config) {
        eprintln!("Application err: {e}");
        process::exit(1);
    }
}
