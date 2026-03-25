use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "github-user-cli")]
pub struct Args {
    #[arg(long)]
    pub username: String,
}
