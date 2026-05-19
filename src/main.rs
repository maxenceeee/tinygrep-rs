use std::{io, process};
use tinygrep::run;

fn main() {
    let stdin = io::stdin();

    run(&mut stdin.lock());

    process::exit(0);
}



