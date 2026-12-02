use clap::Parser;

mod day01;
mod day02;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = 0)]
    day: u8,
}

fn main() {
    let args = Args::parse();

    match args.day {
        1 => day01::run(),
        2 => day02::run(),
        _ => eprintln!("Enter a valid day"),
    }
}

// cargo run -- --day n
