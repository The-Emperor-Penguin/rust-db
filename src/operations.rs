use std::{collections::LinkedList, fmt::write, io::ErrorKind};
use jiff::{ZonedDateTime, Span};
use crate::{db::{self, Nodes, write_hset, write_lpush, write_rpush, write_set}, parser::{self, find_key, find_key_and_value, find_lrange_args, find_multi_get_args, find_multi_set_args}};

pub fn run_operation(op: &str, argumnets: &str, db_index: &mut LinkedList<db::Nodes>, commit: bool) -> Result<bool, &'static str> {
    // Based on operation run the following function

    let mut commit = commit;

    match op {
        "SET" => set_operation(String::from(argumnets), db_index, true, commit),
        "GET" => {
            match get_operation(String::from(argumnets), db_index) {
                Ok(output) => println!("{output}"),
                Err(e) => println!("{e}")
            };
        },
        "EXIT" => exit_operation(argumnets),
        "DEL" => {
            match del_operation(String::from(argumnets), db_index, true) {
                Ok(node) => {
                    let key = node.get_key();
                    println!("Node {key} deleted");
                },
                Err(e) => println!("Failed to delete node, Error: {e}")
            }
        },
        "EXISTS" => exists_operation(argumnets, db_index),
        "MSET" => mset_operation(argumnets, db_index),
        "MGET" => mget_operation(argumnets, db_index),
        "EXPIRE" => match expire_operation(argumnets.to_string(), db_index, true) {
            Ok(_) => println!("1"),
            Err(_) => println!("Error: Could not add expire to node")
        },
        "TTL" => ttl_operation(argumnets, db_index),
        "RANGE" => range_operation(argumnets, db_index),
        "BEGIN" => {commit = begin_operation(commit);},
        "COMMIT" => {commit = commit_operation(db_index, commit);},
        "ABORT" => {commit = abort_operation(db_index, commit);},
        "HSET" => hset_operation(argumnets, db_index, true),
        "HGET" => hget_operation(argumnets, db_index),
        "HGETALL" => hgetall_operation(argumnets, db_index),
        "LPUSH" => lpush_operation(argumnets, db_index, true),
        "RPUSH" => rpush_operation(argumnets, db_index, true),
        "LRANGE" => lrange_operation(argumnets, db_index),
        "INCR" => match incr_operation(String::from(argumnets), db_index) {
            Ok(t) => println!("Key value now: {t}"),
            Err(e) => println!("{e}")
        },
        "DECR" => match decr_operation(String::from(argumnets), db_index) {
            Ok(t) => println!("Key value now: {t}"),
            Err(e) => println!("{e}")
        },
        "FLUSHDB" => flushdb_operation(argumnets, db_index),
        _ => return Err("Command not Found!"),
    }
    Ok(commit)
}

pub fn set_operation(argumnets: String, list: &mut LinkedList<db::Nodes>, write_to_file: bool, commit: bool) {
    let mut found: bool = false;

    let tvalues = match parser::find_key_and_value(argumnets) {
        Ok(val) => val,
        Err(e) => {
            println!("Error while parsing arguments: {e}");
            return;
        }
    };
    
    let key = tvalues.0;
    let value = tvalues.1;


    for node in list.iter_mut() {
        if node.get_key() == key {
            found = true;
            node.update(key.clone(), value.clone(), commit);
        }
    }
    if !found {
        _ = list.push_front_mut(db::Nodes::new(key.clone(), value.clone(), commit));
    }

    if write_to_file && !commit {
        db::write_set(key.as_str(), value.as_str()).expect("Could not write set to db file");
    }
}

pub fn get_operation(argumnets: String, list: &mut LinkedList<db::Nodes>) -> Result<String, &'static str> {

    let key = match parser::find_key(argumnets) {
        Ok(val) => val,
        Err(e) => {
            return Err(e);
        }
    };

    for node in list.iter() {
        if node.get_key() == key {
            return Ok(node.get_value());
        }
    }
    return Err("nil");
}

pub fn exit_operation(argumnets: &str) {

    //Allow arguments to be passed to exit in case of future use and to ensure user wanted to exit

    if !argumnets.is_empty() {
        println!("EXIT does not take any arguments");
        return;
    }
    println!("Exiting...");
    std::process::exit(0);
}

pub fn del_operation(argumnets: String, list: &mut LinkedList<db::Nodes>, write_to_file: bool) -> Result<Nodes, &'static str>{
    let key = match parser::find_key(argumnets) {
        Ok(key) => key,
        Err(e) => return Err(e)
    };
    let pos = match list.iter().position(|x| x.get_key() == key) {
        Some(value) => value,
        None => return Err("No Value Found")
    };
    let mut temp_list = list.split_off(pos);
    let node = match temp_list.pop_front() {
        Some(node) => node,
        None => return Err("Could not find node to split")
    };
    if write_to_file {
        match db::delete_key_to_file(key) {
            Ok(()) => (),
            Err(_) => return Err("Could not delete file")
        };
    }
    list.append(&mut temp_list);

    return Ok(node);
}   

pub fn exists_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    match get_operation(String::from(argumnets), list) {
        Ok(_) => println!("1"),
        Err(e) => println!("0")
    }
}

pub fn mset_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    let key_values = match find_multi_set_args(String::from(argumnets)) {
        Ok(vector) => vector,
        Err(e) => {
            println!("{e}");
            return;
        }
    };
    for items in key_values {
        let key = items.0;
        let value = items.1;
        let set_args = format!("{key} {value}");
        set_operation(set_args, list, true, false);
    }
    
}

pub fn mget_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    let args = find_multi_get_args(String::from(argumnets));
    for arg in args {
        match get_operation(arg.clone(), list) {
            Ok(val) => println!("{val}"),
            Err(e) => println!("Error for key {arg}: {e}")
        };
    }
}

pub fn expire_operation(argumnets: String, list: &mut LinkedList<db::Nodes>, write_to_file: bool) -> Result<(), ErrorKind> {
    let (key, value) = match find_key_and_value(argumnets) {
        Ok(items) => items,
        Err(e) => {
            println!("{e}");
            return Err(ErrorKind::InvalidInput);
        },
    };

    let sec: i64 = match value.trim().parse::<i64>() {
        Ok(sec) if sec >= 0 || !write_to_file => sec,
        Ok(_) => {
            println!("Expiration seconds cannot be negative");
            return Err(ErrorKind::InvalidInput);
        }
        Err(_) => return Err(ErrorKind::InvalidInput)
    };
    for node in list.iter_mut() {
        if node.get_key() == key {
            match node.set_expire(sec) {
                Ok(_) => {
                    if write_to_file {
                        match ZonedDateTime::now().checked_add(Span::new().seconds(sec)) {
                            Ok(time) => match db::write_expire(node.get_key().as_str(), time) {
                                Ok(()) => return Ok(()),
                                Err(_) => {
                                    println!("Could not write expiration to db");
                                    return Err(ErrorKind::Other)
                                }
                            },
                            Err(e) => {
                                println!("{e}");
                                return Err(ErrorKind::InvalidData)
                            }
                        };
                    }
                    return Ok(());
                },
                Err(e) => {
                    println!("{e}");
                    return Err(ErrorKind::Unsupported)
                }
            };
        }
    }
    println!("Could not find Node");
    return Err(ErrorKind::NotFound);
}

pub fn ttl_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    let key = match find_key(argumnets.to_string()) {
        Ok(key) => key,
        Err(e) => {
            println!("{e}");
            return
        }
    }; 
    
    for node in list.iter() {
        if node.get_key() == key {
            match node.get_ttl() {
                Some(ttl) => println!("{ttl}"),
                None => println!("No TTL is set")
            };
            return;
        }
    }
    println!("Could not find node");
}

pub fn range_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    let (start, end) = match find_key_and_value(String::from(argumnets)) {
        Ok(tuple) => tuple,
        Err(e) => {
            println!("Could not find arguments: {e}");
            return;
        }
    };

    for node in list.iter() {
        let key = node.get_key();
        let value = node.get_value();
        if start < key && key < end {
            println!("{value}");
        }
    }
}

pub fn begin_operation(commit: bool) -> bool {
    if commit {
        println!("Already started transaction, keeping transaction open");
    }
    return true
}

pub fn commit_operation(list: &mut LinkedList<db::Nodes>, commit: bool) -> bool {
    if !commit {
        println!("No transaction started");
        return false;
    }
    for node in list.iter_mut() {
        if node.to_commit() {
            node.set_commit(false);
            node.clear_old_val();
            let _ = write_set(node.get_key().as_str(), node.get_value().as_str());
        }
    }
    return false;
}

pub fn abort_operation(list: &mut LinkedList<db::Nodes>, commit: bool) -> bool {
    if !commit {
        println!("No transaction started");
        return false;
    }
    for node in list.iter_mut() {
        if node.to_commit() {
            node.rollback();
        }
    }
    while let Some(pos) = list.iter().position(|x| x.to_commit()) {
        let mut temp_list = list.split_off(pos);
        if temp_list.pop_front().is_none() {
            return false;
        }
        list.append(&mut temp_list);
    }
    return false;
}

pub fn hset_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>, write_to_file: bool) {
    //Reusing function since it has the required functionallity
    let (key, field, value) = match find_lrange_args(String::from(argumnets)) {
        Ok(t) => t,
        Err(e) => {
            println!("{e}");
            return;
        }
    };
    for node in list.iter_mut() {
        if node.get_key() == key {
            node.update_hash(field.clone(), value.clone());
            if write_to_file {
                match write_hset(key.as_str(), field.as_str(), value.as_str()) {
                    Ok(_) => (),
                    Err(_) => println!("Could not write hash set")
                };
            }
            return;
        }
    }
    let mut node = Nodes::new_hash(key.clone());
    node.update_hash(field.clone(), value.clone());
    if write_to_file {
        match write_hset(key.as_str(), field.as_str(), value.as_str()) {
            Ok(_) => (),
            Err(_) => println!("Could not write hash set")
        };
    }
    list.push_front(node);
}

pub fn hget_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    
    let (key, field): (String, String) = match find_key_and_value(String::from(argumnets)) {
        Ok((key, value)) => (key, value),
        Err(e) => {
            println!("{e}");
            (String::new(), String::new())
        }
    };
    for node in list.iter() {
        if node.get_key() == key {
            match node.get_hash(&field) {
                Some(value) => println!("{value}"),
                None => println!("0")
            }
        }
    }
}

pub fn hgetall_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    let key = match find_key(String::from(argumnets)) {
        Ok(key) => key,
        Err(e) => {
            println!("{e}");
            return;
        }
    };
    
    for node in list.iter() {
        if &node.get_key() == &key {
            let hash_list = match node.get_hash_list() {
                Some(t) => t,
                None => {
                    println!("No Hashes Exit");
                    return;
                }
            };
            for item in hash_list {
                let value = &item.1;
                println!("{value}");
            }
        }
    }
    
}

pub fn lpush_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>, write_to_file: bool) {
    let (key, value): (String, String) = match find_key_and_value(String::from(argumnets)) {
        Ok((key, value)) => (key, value),
        Err(e) => {
            println!("{e}");
            (String::new(), String::new())
        }
    };

    if key.trim().is_empty() || value.trim().is_empty() {
        println!("Key or value is empty!");
        return
    }

    for node in list.iter_mut() {
        if node.get_key() == key {
            if node.list_exists() {
                match node.prepend_list(value.clone()) {
                    Ok(_) => {
                        if write_to_file {
                            match write_lpush(&key, &value) {
                                Ok(_) => (),
                                Err(e) => println!("Could not write push: {e}")
                            };
                        }
                        return;
                    },
                    Err(e) => {
                        println!("{e}");
                        return;
                    }
                };
            }
        }
    }
    

    let mut node = Nodes::new_list(key.clone());
    match node.prepend_list(value.clone())  {
        Ok(_) => (),
        Err(e) => {
            println!("{e}");
            return;
        }
    };

    list.push_front(node);

    if write_to_file {
        match write_lpush(&key, &value) {
            Ok(_) => (),
            Err(e) => println!("Could not write push: {e}")
        }
    }

}

pub fn rpush_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>, write_to_file: bool) {
    let (key, value): (String, String) = match find_key_and_value(String::from(argumnets)) {
        Ok((key, value)) => (key, value),
        Err(e) => {
            println!("{e}");
            (String::new(), String::new())
        }
    };

    if key.trim().is_empty() || value.trim().is_empty() {
        println!("Key or value is empty!");
        return
    }

    for node in list.iter_mut() {
        if node.get_key() == key {
            if node.list_exists() {
                match node.append_list(value.clone()) {
                    Ok(_) => {
                        if write_to_file {
                            match write_rpush(&key, &value) {
                                Ok(_) => (),
                                Err(e) => println!("Could not write push: {e}")
                            };
                        }
                        return;
                    },
                    Err(e) => {
                        println!("{e}");
                        return;
                    }
                };
            }
        }
    }
    

    let mut node = Nodes::new_list(key.clone());
    match node.append_list(value.clone()) {
        Ok(_) => (),
        Err(e) => {
            println!("{e}");
            return;
        }
    };

    list.push_front(node);

    if write_to_file {
        match write_rpush(&key, &value) {
            Ok(_) => (),
            Err(e) => println!("Could not write push: {e}")
        }
    }
    
}

pub fn lrange_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    let (key, start, stop) = match find_lrange_args(String::from(argumnets)) {
        Ok(t) => t,
        Err(e) => {
            println!("{e}");
            return;
        }
    };

    let start = match start.parse::<usize>() {
        Ok(start) => start,
        Err(e) => {
            println!("start value NaN: {e}");
            return;
        }
    };
    let stop = match stop.parse::<usize>() {
        Ok(stop) => stop,
        Err(e) => {
            println!("stop value NaN: {e}");
            return;
        }
    };

    for node in list.iter() {
        let node_key = node.get_key();
        if node_key == key {
            let node_list = match node.get_list() {
                Some(node_list) => node_list.to_owned(),
                None => {
                    println!("Nothing in list");
                    return
                }
            };
            if stop >= node_list.len() {
                println!(
                    "Error: stop range ({stop}) exceeds list length ({})",
                    node_list.len()
                );
                return;
            }
            let mut index = 0;
            for item in node_list.iter() {
                if index < start || stop < index {
                    index += 1;
                    continue
                }
                println!("{item}");
                index += 1;
            }
            return;
        }
    }
}

pub fn incr_operation(argumnets: String, list: &mut LinkedList<db::Nodes>) -> Result<isize, &'static str> {
    let arguments = argumnets.trim();
    let mut number: isize = match arguments.parse::<isize>() {
        Ok(number) => number,
        Err(_) => return Err("Key is not a number")
    };

    let mut val = String::new();
    for node in list.iter() {
        if node.get_key() == arguments {
            val = node.get_value();
            number += 1;
        }
        
    }
    
            if val.is_empty() {
                return Err("could not find key");
            }
    set_operation(format!("{number} {val}"), list, true, false);
    match del_operation(format!("{arguments}"), list, true) {
        Ok(t) => {
            let printkey = t.get_key();
            println!("{printkey}");
        },
        Err(e) => println!("{e}")
    };

    return Ok(number);
}

pub fn decr_operation(argumnets: String, list: &mut LinkedList<db::Nodes>) -> Result<isize, &'static str> {
    let arguments = argumnets.trim();
    let mut number: isize = match arguments.parse::<isize>() {
        Ok(number) => number,
        Err(_) => return Err("Key is not a number")
    };

    let mut val = String::new();
    for node in list.iter() {
        if node.get_key() == arguments {
            val = node.get_value();
            number -= 1;
        }
        
    }
    
            if val.is_empty() {
                return Err("could not find key");
            }
    set_operation(format!("{number} {val}"), list, true, false);
    match del_operation(format!("{arguments}"), list, true) {
        Ok(t) => {
            let printkey = t.get_key();
            println!("{printkey}");
        },
        Err(e) => println!("{e}")
    };

    return Ok(number);
}

pub fn flushdb_operation(argumnets: &str, list: &mut LinkedList<db::Nodes>) {
    if !argumnets.is_empty() {
        println!("FLUSHDB does not take any arguments");
        return;
    }
    list.clear();
    db::delete_file();
}
