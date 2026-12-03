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

pub fn find_key_and_value(arg: String) -> Result<(String, String), &'static str>{
    let split_str: Vec<&str> = arg.split(" ").collect();
    if split_str.len() > 2 {
        return Err("More than just Key, Value pair.");
    }
    else if split_str.is_empty() {
        return Err("No arguments provided");
    }

    let key = match split_str.get(0) {
        Some(val) => *val,
        None => return Err("Key not found in args")
    };
    let value = match split_str.get(1) {
        Some(val) => *val,
        None => return Err("Value not found in args")
    };
    
    return Ok((String::from(key), String::from(value)));
}

pub fn find_key(arg: String) -> Result<String, &'static str> {
    if arg.trim().is_empty() {
        return Err("No arguments provided");
    }
    
    let split_str: Vec<&str> = arg.split(" ").collect();
    if split_str.len() > 1 {
        return Err("More than just Key in args");
    }

    let key = match split_str.get(0) {
        Some(val) => *val,
        None => return Err("Key not found in args")
    };

    return Ok(String::from(key));

    }

pub fn find_multi_get_args(s: String) -> Vec<String> {
    
    let mut output: Vec<String> = Vec::new();
    let split_str: Vec<&str> = s.split(' ').collect();
    for arg in split_str {
        output.push(String::from(arg.trim()));
    }
    return output
}

pub fn find_lrange_args(s: String) -> Result<(String, String, String), &'static str> {
    
    let split_str: Vec<&str> = s.split(' ').collect();
    if split_str.len() != 3 {
        return Err("Only 3 arguments allowed")
    }
    let key = match split_str.get(0) {
        Some(val) => val.to_string(),
        None => return Err("Only 3 arguments allowed")
    };
    let start = match split_str.get(1) {
        Some(val) => val.to_string(),
        None => return Err("Only 3 arguments allowed")
    };;
    let stop = match split_str.get(2) {
        Some(val) => val.to_string(),
        None => return Err("Only 3 arguments allowed")
    };
    return Ok((key, start, stop))
}

pub fn find_multi_set_args(s: String) -> Result<Vec<(String, String)>, &'static str> {
    let mut output: Vec<(String, String)> = Vec::new(); 

    let split_str: Vec<&str> = s.split(' ').collect();

    if (split_str.len() % 2) == 1 {
        return Err("Does not have proper key value pairs");
    }

    let mut string_store: String = String::new();

    let mut key: bool = true; 

    for arg in split_str {
        if key {
            string_store = String::from(arg);
            key = false;
        }
        else {
            output.push((string_store.clone(), String::from(arg)));
            key = true;
        }
    }
    return Ok(output);
}

pub fn find_operation_and_args(s: String) -> Result<(String, String), &'static str> {
    let split_input: Vec<&str> = s.split(' ').collect();

    // Grab the first word which should be the command and if getting it fails then return error
    let op = match split_input.first() {
        Some(val) => *val,
        None => return Err("Could not find operator in input")
    };

    // Get operation into proper string format
    let op_str = String::from(op);

    // Create string for arguments to be added to
    let mut args = String::new();

    // Add all arguments into args
    for arg in split_input {
        if op_str != arg {
            args.push_str(arg);
            args.push(' ');
        }
    }

    args.pop();

    Ok((op_str, args))
}