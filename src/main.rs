use std::env;
use std::process;

use rs_regex_engine::Regex;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("Usage: rs-regex-engine PATTERN TEXT");
        process::exit(2);
    }
    match Regex::compile(&args[0]) {
        Ok(re) => {
            let spans = re.find_all(&args[1]);
            if spans.is_empty() {
                process::exit(1);
            }
            for (start, end) in spans {
                println!("{start}..{end}: {}", &args[1][start..end]);
            }
        }
        Err(err) => {
            eprintln!("compile error: {err}");
            process::exit(2);
        }
    }
}
