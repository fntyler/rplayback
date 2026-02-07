use clap::Parser;
use rand::Rng;
use chrono::{DateTime, Utc};

#[derive(Debug)]
#[derive(Parser)]
#[command(version, about, long_about = None)]

struct Cli {
    #[arg(short, long)]
    title: String,
    #[arg(short, long)]
    watched: bool,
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
    datetime: String,
}

impl Movie {
    fn build(title: String, uid: Uid, watched: bool, datetime: String) -> Movie {
        Movie {
            title,
            uid,
            watched,
            datetime,
        }
    }
}

fn print_output(movie: Movie) {
    println!(
        "title: {} uid: {:?} watched: {}, datetime: {}",
        movie.title,
        movie.uid.number,
        movie.watched,
        movie.datetime,
    );
}

fn calculate_datetime() -> String {
    let now: DateTime<Utc> = Utc::now();
    let datetime: String = now.format("%Y-%m-%dT%H:%M:%S%z").to_string();
    datetime
}


fn main() {
    // read from stdin
    let cli = Cli::parse();

    let title = cli.title;
    //let watched = true;
    let watched = cli.watched;
    let uid = Uid::generate();
    let datetime = calculate_datetime();
    let movie = Movie::build(title, uid, watched, datetime);

    print_output(movie);

    // read from json
    
    // write to json
    // write to stdout

}
