//use std::io;
//use std::path::PathBuf;

use clap::Parser;
use rand::Rng;

#[derive(Debug)]
#[derive(Parser)]
#[command(version, about, long_about = None)]

struct Cli {
    #[arg(short, long)]
    title: String,
}

struct Uid {
    number: u64
}

impl Uid {
    fn generate() -> Uid {
        let mut rng = rand::rng();
        let random_number: u64 = rng
            .random_range(1_000_000..=9_999_999);
        Uid { number: random_number }
    }
}

struct Movie {
    title: String,
    uid: Uid,
    watched: bool,
}

impl Movie {
    fn build(title: String, uid: Uid, watched: bool) -> Movie {
        Movie {
            title,
            uid,
            watched,
        }
    }
}

fn print_output(movie: Movie) {
    println!(
        "title: {} uid: {:?} watched: {}",
        movie.title,
        movie.uid.number,
        movie.watched
    );
}


fn main() {
    // read from stdin
    let cli = Cli::parse();

    //let title = String::from("Marty Supreme");
    //let uid = 3200100;
    let title = cli.title;
    let watched = true;
    let uid = Uid::generate();
    let movie = Movie::build(title, uid, watched);
    print_output(movie);

    // read from json
    
    // write to json
    // write to stdout

}
