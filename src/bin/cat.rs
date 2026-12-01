use std::env;
use std::fs;
use std::io;
use std::io::{BufRead, BufReader, Write};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Example: cat [File-Name]");
    } else {
        let f = fs::File::open(&args[1]).expect("Cannot Read File!");
        let r = BufReader::new(f);
        let s = io::stdout();
        let mut o = s.lock();

        for line in r.lines() {
            writeln!(o, "{}", line.expect("Cannot Read File!")).unwrap();
        }
    }
}
