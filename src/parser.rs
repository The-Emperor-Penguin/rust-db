use std::io::{self, Write};

const PROMPT: char = '>';

pub fn read_input() -> Result<String, io::Error>{
    print!("{PROMPT} ");
    // Print macro does not flush stdout so we have to do it manually
    io::stdout().flush()?;

    let mut buffer = String::new();

    std::io::stdin().read_line(&mut buffer)?;

    Ok(buffer)
}


pub fn find_operation_and_args(s: String) -> Result<(String, String), &'static str> {
    let split_input: Vec<&str> = s.split(' ').collect();

    // Grab the first word which should be the command and if getting it fails then return error
    let op = split_input.first().ok_or("No OP Found")?;

    // Get operation into proper string format
    let op_str = String::from(*op);

    // Create string for arguments to be added to
    let mut args = String::new();

    // Add all arguments into args
    for arg in split_input {
        if op_str != arg {
            args.push_str(arg);
        }
    }

    Ok((op_str, args))
}