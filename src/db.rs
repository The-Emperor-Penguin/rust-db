use std::collections::LinkedList;
use std::{fs, fs::File};
use std::io::{Write, BufRead, BufReader, self};
use crate::operations;

const DB_FILE: &str = "data.db";

#[derive(Clone)]
pub struct Nodes {
    key: String,
    value: String,
}
impl Nodes {
    pub fn get_key(&self) -> String {
        self.key.to_string()
    }

    pub fn get_value(&self) -> String {
        self.value.to_string()
    }

    pub fn new(key: String, value: String) -> Self {
        Nodes {key, value}
    }
    pub fn update(&mut self, key: String, value: String) {
        self.key = key;
        self.value = value;
    }
}


pub fn build_index() -> Result<LinkedList<Nodes>, io::Error> {
    let mut list: LinkedList<Nodes> = LinkedList::new();
    
    //TODO: Need to change it so we can match case the first section of each line
    let buf: BufReader<File> = match read_file() {
        Ok(buf) => buf,
        Err(_e) => return Ok(LinkedList::new())
    };
    for line in buf.lines() {
        let line: String = match line {
            Ok(line) => line,
            Err(e) => return Err(e)
        };

        if line.is_empty() {
            return Ok(list)
        }

        let mut sections: Vec<&str> = line.split(":").collect();
        let first_sections = match sections.first() {
            Some(first_sec) => first_sec,
            None => return Err(io::Error::new(io::ErrorKind::InvalidData, "Could not access first part of db in row"))
        };

        let test_args = "test";

        match *first_sections {
            "S" => {
                if sections.len() > 3 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File curropted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                operations::set_operation(arguments, &mut list, false);
            },
            "SH" => operations::hset_operation(test_args, &mut list),
            "LSA" => operations::rpush_operation(test_args, &mut list),
            "LSP" => operations::lpush_operation(test_args, &mut list),
            "SE" => operations::expire_operation(test_args, &mut list),
            "DEL" => {
                if sections.len() > 2 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File curropted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                let _ = operations::del_operation(arguments, &mut list, false);
            },
            _ => println!("DB is Corrupted")
        }
    }

    Ok(list)
}

pub fn read_file() -> Result<BufReader<File>, &'static str> {
    let file_exists = match fs::exists(DB_FILE) {
        Ok(exists) => exists,
        Err(_) => return Err("Can not deterimne if file exists!")
    };
    if file_exists {
        let f = match File::open(DB_FILE) {
            Ok(file) => file,
            Err(_) => return Err("File could not open!")
        };
        let reader = BufReader::new(f);        
        return Ok(reader);
    }
    else {
        return Err("No file found!");
    }
}

pub fn write_set(key: &str, value: &str) -> std::io::Result<()> {
    let mut output = String::from("S:");
    output.push_str(key);
    output.push_str(":");
    output.push_str(value);
    output.push_str("\n");
    write_to_file(output.as_str())?;
    Ok(())
}

pub fn add_set(key: &str, value: &str) {

    match write_set(key, value) {
        Ok(_) => {},
        Err(_) => {
            println!("Could not write data to file!");
            return;
        }
    }
}

fn write_to_file(output: &str) -> std::io::Result<()> {
    
    if fs::exists("data.db")? {
        let mut f = File::options().append(true).open(DB_FILE)?;
        f.write_all(output.as_bytes())?;
    }
    else {
        let mut f = File::create(DB_FILE)?;
        let _ = f.write_all(output.as_bytes());
    }
    Ok(())
}

pub fn delete_file() -> std::io::Result<()>{
    fs::remove_file(DB_FILE)
}

pub fn delete_key_to_file(key: String) -> std::io::Result<()> {
    let mut output = String::from("DEL:");
    output.push_str(key.as_str());
    output.push_str("\n");
    write_to_file(output.as_str())?;
    Ok(())
}

//Create db file
//Setup db structure
//Functions to access db structure
//Read db file
