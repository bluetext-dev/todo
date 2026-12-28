mod bluetext;
mod session;

use api_wire::{NewTodoWire, RefusalWire, TodoListWire};
use clap::{Parser, Subcommand};
use reqwest::blocking::{Client, RequestBuilder};
use session::Session;

/// Your todos, in the terminal
#[derive(Parser)]
#[command(name = "todo", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Sign in, in the browser
    Login,
    /// Sign out
    Logout,
    /// Show your todos
    List,
    /// Add a todo
    Add {
        #[arg(required = true)]
        title: Vec<String>,
    },
}

fn main() {
    if let Err(why) = run(Cli::parse().command) {
        eprintln!("{why}");
        std::process::exit(1);
    }
}

fn run(command: Command) -> Result<(), String> {
    let config = bluetext::config::open().map_err(|fault| fault.to_string())?;
    let url = |link: &str| {
        let link = config.link(link).map_err(|fault| fault.to_string())?;
        Ok::<_, String>(link.coordinate.url())
    };
    let session = Session {
        issuer: format!("{}/v2/oauth-anonymous", url("identity")?),
        dir: config
            .data_dir()
            .ok_or("there is no place to keep the session")?,
        command: config.install_id().unwrap_or("todo").to_string(),
    };
    let todos = format!("{}/todos", url("api")?);
    let http = Client::new();

    match command {
        Command::Login => session.login(),
        Command::Logout => session.logout(),
        Command::List => call(&session, http.get(todos)),
        Command::Add { title } => {
            let title = title.join(" ");
            call(&session, http.post(todos).json(&NewTodoWire { title }))
        }
    }
}

fn unreached(why: impl std::fmt::Display) -> String {
    format!("The app cannot be reached right now: {why}")
}

/// Every call answers with the whole list, so every command ends by printing it.
fn call(session: &Session, request: RequestBuilder) -> Result<(), String> {
    let answer = request
        .bearer_auth(session.access_token()?)
        .send()
        .map_err(unreached)?;
    match answer.status().as_u16() {
        200 => {
            let list: TodoListWire = answer.json().map_err(|e| e.to_string())?;
            if list.todos.is_empty() {
                println!("Nothing to do yet.");
            }
            for todo in list.todos {
                println!("[{}] {}", if todo.done { "x" } else { " " }, todo.title);
            }
            Ok(())
        }
        401 => Err(session.signed_out()),
        422 => Err(match answer.json().map_err(|e| e.to_string())? {
            RefusalWire::NoSuchTodo => "That todo is gone.".to_string(),
            RefusalWire::TitleEmpty => "A todo needs a title.".to_string(),
        }),
        status => Err(format!("The api answered {status}.")),
    }
}
