use crate::cli::Args;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT};
use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize, Debug)]
struct GitHubUser {
    login: String,
    name: Option<String>,
    public_repos: u32,
    followers: u32,
    following: u32,
    html_url: String,
    bio: Option<String>,
}

pub fn run(args: Args) -> Result<(), Box<dyn Error>> {
    let url = format!("https://api.github.com/users/{}", args.username);

    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static("github-user-cli"));

    let client = Client::builder().default_headers(headers).build()?;

    let response = client.get(url).send()?;

    if !response.status().is_success() {
        return Err(format!("Request failed with status: {}", response.status()).into());
    }

    let user: GitHubUser = response.json()?;

    println!("Username: {}", user.login);
    println!(
        "Name: {}",
        user.name.unwrap_or_else(|| "Not available".to_string())
    );
    println!("Public repos: {}", user.public_repos);
    println!("Followers: {}", user.followers);
    println!("Following: {}", user.following);
    println!("Profile: {}", user.html_url);

    if let Some(bio) = user.bio {
        println!("Bio: {}", bio);
    }

    Ok(())
}
