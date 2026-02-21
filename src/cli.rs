use clap::Parser;


#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short, long)]
    pub title: String,
    #[arg(short, long)]
    pub watched: bool,
}
