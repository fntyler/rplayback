//use std::io;
//use std::path::PathBuf;

//use clap::Parser;
use rand::Rng;

//#[derive(Parser)]
//#[command(name = "app")]
//#[command(version = "1.0")]
//#[command(about = "this is an app", long_about = None)]

#[derive(Debug)]

//struct Cli {
//    #[arg(long)]
//    two: String,
//    #[arg(long)]
//    one: String,
//}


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
}

impl Movie {
    fn build(title: String, uid: Uid) -> Movie {
        Movie {
            title,
            uid,
        }
    }
}

fn main() {
    // read from stdin

    let title = String::from("Marty Supreme");
    //let uid = 3200100;
    let uid = Uid::generate();
    let movie = Movie::build(title, uid);
    println!("title: {} uid: {:?}", movie.title, movie.uid.number)

    // read from json
    
    // write to json
    // write to stdout

}
