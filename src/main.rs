use rust_lox::lox::Lox;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    for arg in &args {
        println!("{}", arg);
    }

    let lox = Lox::new();

    if args.len() > 2 {
        eprintln!("Usage: rlox [script]");
        std::process::exit(64);
    } else if args.len() == 2 {
        lox.run_file(&args[1]);
    } else {
        lox.run_prompt();
    }
}
