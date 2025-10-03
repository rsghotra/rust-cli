use clap::{Parser, Subcommand};


#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A simple todo list manager")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Add { task: String },
    List,
    Complete { id: usize},
    Remove { id: usize},
}

fn main() {
    let cli =  Cli::parse();

    match cli.command {
        Some(Commands::Add { task } ) => {
            println!("Adding task: {}", task);
        }
        Some(Commands::List ) => {
            println!("Listing all tasks");
        }
        Some(Commands::Complete { id } ) => {
            println!("Completed task {}", id);
        }
        Some(Commands::Remove { id } ) => {
            println!("Removing task {}", id);
        }
        None => {
            println!("(No Command provided) Showing your tasks..");
        }
    }
}
