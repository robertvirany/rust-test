use std::env

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        println!("argv: {}" args[1]);
    } else {
        println!("argv empty");
    }
}
