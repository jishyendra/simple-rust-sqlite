#![allow(unused)]
use std::io::{self, Write};
use std::process;
use std::result::Result;

enum CMD_RESULT {
    SUCCESS,
    UNRECOGNIZED,
}

enum DDL_CMD {
    CREATE,
    RENAME,
}

enum DML_CMD {
    SELECT,
    INSERT,
    DELETE,
}

fn main() {
    welcome_prompt();
    let mut prompt = String::from("");
    loop {
        print_prompt();
        match io::stdin().read_line(&mut prompt) {
            Ok(str) => {
                handle_prompt(&mut prompt.trim());
                prompt.clear();
            }
            Err(_) => {
                println!("Invalid command");
                process::exit(0);
            }
        }
    }
}

fn handle_prompt(prompt: &str) {
    match prompt.chars().nth(0) {
        Some('.') => {
            run_meta_command(&prompt);
        }
        Some(_) => {
            run_statement(&prompt);
        }
        None => {
            println!("Invalid prompt");
        }
    }
}

fn run_statement(cmd: &str) -> CMD_RESULT {
    println!("Executing statement ...");

    match cmd {
        "insert" => {
            println!("Inserting ...");
            CMD_RESULT::SUCCESS
        }
        "delete" => {
            println!("Deleting ...");
            CMD_RESULT::SUCCESS
        }
        "create" => {
            println!("Creating...");
            CMD_RESULT::SUCCESS
        }
        "select" => {
            println!("Selecting...");
            CMD_RESULT::SUCCESS
        }
        _ => {
            println!("Invalid Query: {:?}", cmd);
            CMD_RESULT::UNRECOGNIZED
        }
    }
}

fn run_meta_command(cmd: &str) -> CMD_RESULT {
    match cmd {
        ".exit" => {
            println!("Exiting ...");
            process::exit(0);
        }
        ".help" => {
            println!("========== \n HELP Document\n ==========\n");
            CMD_RESULT::SUCCESS
        }
        _ => {
            println!("Invalid command: {:?}", cmd);
            CMD_RESULT::UNRECOGNIZED
        }
    }
}

fn welcome_prompt() {
    println!("\n Welcome to SQLite DB \n Enter '.help' for help\n To exit enter '.exit'");
}

fn print_prompt() {
    print!("~ ");
    io::stdout().flush().unwrap();
}
