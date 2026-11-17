#![deny(clippy::disallowed_methods)]

mod parser;
mod operations;
mod db;

fn get_and_run_command() {
    let mut list = match db::build_index() {
        Ok(list) => list,
        Err(e) => {
            std::process::exit(16)
        }
    };
    loop {
        let command_input = parser::read_input().expect("Could not read user input");
        let (operation, argumnets) = parser::find_operation_and_args(command_input).expect("Could not parse user input");
        match operations::run_operation(operation.trim(), argumnets.trim(), &mut list) {
            Ok(_) => (),
            Err(e) => println!("{e}")
        }
    }
}

fn main() {
    get_and_run_command();
}