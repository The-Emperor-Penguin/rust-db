#![deny(clippy::disallowed_methods)]

mod parser;
mod operations;
mod db;

#[cfg(test)]
mod tests;

fn get_and_run_command() {
    let mut index = match db::build_index() {
        Ok(index) => index,
        Err(_e) => {
            std::process::exit(16)
        }
    };
    let mut to_commit = false;
    loop {
        let command_input = parser::read_input().expect("Could not read user input");
        let (operation, arguments) = parser::find_operation_and_args(command_input).expect("Could not parse user input");
        to_commit = match operations::run_operation(operation.trim(), arguments.trim(), &mut index, to_commit) {
            Ok(com) => com,
            Err(e) => {
                println!("{e}");
                continue
            }
        }
    }
}

fn main() {
    get_and_run_command();
}