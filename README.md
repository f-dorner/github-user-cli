# GitHub User CLI
A command-line tool written in Rust that fetches and displays basic public GitHub user information.
Given a username, the tool sends a request to the GitHub API and prints a short profile summary directly in the terminal.

## Features
- Fetch public GitHub user data by username
- Display key profile information
- Simple command-line interface
- Clear error output for failed requests
- Uses the GitHub public API

## Tech Stack
- Rust
- `clap` for command-line argument parsing
- `reqwest` for HTTP requests
- `serde` for JSON deserialization

## Usage
Run the tool from the project directory:
```
cargo run -- --username <github_username>
```
Example:
```
cargo run -- --username torvalds
```
Run the built executable after building the project:
```
target/release/github-user-cli.exe --username torvalds
```


