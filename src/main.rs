use clap::Parser;
use rand::Rng;
use chrono::{DateTime, Utc};
use std::env;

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

struct Datetime {
    rfc3339: String
}

impl Datetime {
    fn calculate_utc() -> Datetime {
        let now: DateTime<Utc> = Utc::now();
        let datetime = now.format("%Y-%m-%dT%H:%M:%S%z").to_string();
        Datetime { rfc3339: datetime }
    }
}

struct Movie {
    title: String,
    uid: Uid,
    watched: bool,
    datetime: Datetime,
}

impl Movie {
    fn build(title: String, uid: Uid, watched: bool, datetime: Datetime) -> Movie {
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
        "title: {} uid: {:?} watched: {}, datetime: {:?}",
        movie.title,
        movie.uid.number,
        movie.watched,
        movie.datetime.rfc3339,
    );
}


fn main() {
    // read env vars
    //let api_key = env::var("API_KEY");
    let env_var = "API_KEY";

    match env::var(env_var) {
        Ok(_) => println!("{env_var} found"),
        Err(e) => println!("Error: {}", e),
    }

    let api_key = env::var(env_var)
        .ok()
        .and_then(|api_key| api_key.parse::<String>().ok())
        .unwrap();
    println!("{:?}", api_key);

    // read from stdin
    let cli = Cli::parse();

    let title = cli.title;
    //let watched = true;
    let watched = cli.watched;
    let uid = Uid::generate();
    let datetime = Datetime::calculate_utc();
    let movie = Movie::build(title, uid, watched, datetime);

    print_output(movie);

    // read from json
    
    // write to json
    // write to stdout

}
