use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "makers-key", version, about = "A local-first password manager")]
struct Cli {}

fn main() {
    let _cli = Cli::parse();

    println!("Maker's Key");
}
