mod parser;
mod operations;
mod db;

fn get_and_run_command() {
    let command_input = parser::read_input().unwrap();
    let (operation, argumnets) = parser::find_operation_and_args(command_input).unwrap();
    operations::run_operation(operation.as_str(), argumnets.as_str()).unwrap();

}

fn main() {
    get_and_run_command();
}