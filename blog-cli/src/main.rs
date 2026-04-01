use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

use blog_client::{BlogClient, Transport};

const DEFAULT_HTTP_ADDR: &str = "http://localhost:8080";
const DEFAULT_GRPC_ADDR: &str = "http://localhost:50051";
const TOKEN_FILE: &str = ".blog_token";

#[derive(Parser)]
#[command(name = "blog-cli", about = "CLI client for the blog server")]
struct Cli {
    #[arg(long, global = true)]
    grpc: bool,

    #[arg(long, global = true)]
    server: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Register {
        #[arg(long)]
        username: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
    },

    Login {
        #[arg(long)]
        username: String,
        #[arg(long)]
        password: String,
    },
    Create {
        #[arg(long)]
        title: String,
        #[arg(long)]
        content: String,
    },
    Get {
        #[arg(long)]
        id: i64,
    },
    Update {
        #[arg(long)]
        id: i64,
        #[arg(long)]
        title: String,
        #[arg(long)]
        content: Option<String>,
    },
    Delete {
        #[arg(long)]
        id: i64,
    },
    List {
        #[arg(long, default_value = "10")]
        limit: i64,
        #[arg(long, default_value = "0")]
        offset: i64,
    },
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();

    let transport = if cli.grpc {
        let addr = cli.server.unwrap_or_else(|| DEFAULT_GRPC_ADDR.to_string());
        Transport::Grpc(addr)
    } else {
        let addr = cli.server.unwrap_or_else(|| DEFAULT_HTTP_ADDR.to_string());
        Transport::Http(addr)
    };

    let mut client = BlogClient::new(transport).await?;

    if let Some(token) = load_token() {
        client.set_token(token);
    }

    match cli.command {
        Commands::Register { username, email, password } => {
            let resp = client.register(&username, &email, &password).await?;
            save_token(&resp.token)?;
            println!("Registered successfully!");
            println!("  User: {} (id: {})", resp.user.username, resp.user.id);
            println!("  Email: {}", resp.user.email);
            println!("  Token saved to {}", TOKEN_FILE);
        }
        Commands::Login { username, password } => {
            let resp = client.login(&username, &password).await?;
            save_token(&resp.token)?;
            println!("Logged in successfully!");
            println!("  User: {} (id: {})", resp.user.username, resp.user.id);
            println!("  Token saved to {}", TOKEN_FILE);
        }
        Commands::Create { title, content } => {
            let post = client.create_post(&title, &content).await?;
            println!("Post created:");
            print_post(&post);
        }
        Commands::Get { id } => {
            let post = client.get_post(id).await?;
            print_post(&post);
        }
        Commands::Update { id, title, content } => {
            let content = match content {
                Some(content) => content,
                None => {
                    let existing = client.get_post(id).await?;
                    existing.content
                }
            };
            let post = client.update_post(id, &title, &content).await?;
            println!("Post updated:");
            print_post(&post);
        }
        Commands::Delete { id } => {
            client.delete_post(id).await?;
            println!("Post {} deleted successfully.", id);
        }
        Commands::List { limit, offset } => {
            let resp = client.list_posts(limit, offset).await?;
            println!("Posts ({} total, showing {}-{}):", resp.total, resp.offset + 1, resp.offset + resp.posts.len() as i64);
            println!("{}", "-".repeat(60));
            for post in &resp.posts {
                print_post(post);
                println!("{}", "-".repeat(60));
            }
        }
    }

    Ok(())
}

fn token_path() -> PathBuf {
    PathBuf::from(TOKEN_FILE)
}

fn save_token(token: &str) -> Result<()> {
    std::fs::write(token_path(), token)?;
    Ok(())
}

fn load_token() -> Option<String> {
    std::fs::read_to_string(token_path()).ok().map(|t| t.trim().to_string())
}

fn print_post(post: &blog_client::Post) {
    println!("  ID:        {}", post.id);
    println!("  Title:     {}", post.title);
    println!("  Content:   {}", post.content);
    println!("  Author ID: {}", post.author_id);
    println!("  Created:   {}", post.created_at);
    println!("  Updated:   {}", post.updated_at);
}
