use std::collections::LinkedList;
use std::{fs, fs::File};
use std::io::{Write, BufRead, BufReader, self};
use jiff::tz::TimeZone;
use jiff::{ZonedDateTime, Span, Timestamp};
use crate::operations;

const DB_FILE: &str = "data.db";

#[derive(Clone)]
pub struct Nodes {
    key: String,
    value: String,
    // Committed means that it needs to be committed to the database
    committed: bool,
    hash_map: Option<LinkedList<(String,String)>>,
    expiration: Option<ZonedDateTime>,
    list: Option<LinkedList<String>>,
    old_val: Option<String>,
}
impl Nodes {

    pub fn to_commit(&self) -> bool {
        self.committed
    }

    pub fn set_commit(&mut self, commit: bool) {
        self.committed = commit;
    }

    pub fn clear_old_val(&mut self) {
        self.old_val = None;
    }

    pub fn rollback(&mut self) -> bool {
        if let Some(old) = self.old_val.take() {
            self.value = old;
            self.committed = false;
            return true;
        }
        false
    }

    pub fn get_key(&self) -> String {
        self.key.to_string()
    }

    pub fn get_value(&self) -> String {
        self.value.to_string()
    }

    pub fn get_list(&self) -> &Option<LinkedList<String>> {
        return &self.list
    }

    pub fn new(key: String, value: String, committed: bool) -> Self {
        Nodes {key, value, list: None, expiration: None, committed, hash_map: None, old_val: None}
    }

    pub fn new_hash(key: String) -> Self{
        let map: LinkedList<(String, String)> = LinkedList::new();
        Nodes {key, value: String::new(), list: None, expiration: None, committed: false, hash_map: Some(map), old_val: None}
    }

    pub fn get_hash_list(&self) -> &Option<LinkedList<(String, String)>> {
        &self.hash_map
    }

    pub fn get_hash(&self, field: &String) -> Option<String> {
        match &self.hash_map {
            Some(hash_map) => {
                for item in hash_map.iter() {
                    if &item.0 == field {
                        return Some(item.1.clone());
                    }
                }
            },
            None => return None
        }
        return None
    }

    pub fn update_hash(&mut self, field: String, value: String) {
        let map = match &mut self.hash_map {
            Some(map) => map,
            None => {
                println!("No map on node");
                return;
            }
        };
        for item in map.iter_mut() {
            if item.0 == field {
                item.1 = value;
                return;
            }
        }
        map.push_front((field, value));
    }

    pub fn update(&mut self, key: String, value: String, commit: bool) {
        if commit && !self.committed {
            self.old_val = Some(self.value.clone());
            self.committed = true;
        }
        self.key = key;
        self.value = value;
        self.expiration = None;
    }
    pub fn new_list(key: String) -> Self {
        let list: LinkedList<String> = LinkedList::new();
        Nodes {key, value: String::new(), list: Some(list), expiration: None, committed: false, hash_map: None, old_val: None}
    }
    pub fn update_list(&mut self, key: String, list: LinkedList<String>) {
        self.key = key;
        self.list = Some(list)
    }

    pub fn prepend_list(&mut self, value: String) -> Result<(), &'static str>{
        match &mut self.list {
            Some(list) => Ok(list.push_front(value)),
            None => Err("List Does not exist")
        }
    }

    pub fn append_list(&mut self, value: String) -> Result<(), &'static str> {
        match &mut self.list {
            Some(list) => Ok(list.push_back(value)),
            None => Err("List Does not exist")
        }
    }

    pub fn pop_front_list(&mut self) -> Option<String> {
        match &mut self.list {
            Some(list) => list.pop_front(),
            None => None,
        }
    }

    pub fn pop_back_list(&mut self) -> Option<String> {
        match &mut self.list {
            Some(list) => list.pop_back(),
            None => None,
        }
    }

    pub fn list_exists(&self) -> bool {
        match &self.list {
            Some(_list) => true,
            None => false
        }
    }

    pub fn set_expire(&mut self, seconds: i64) -> Result<(), &'static str>{
        let time = match ZonedDateTime::now().checked_add(Span::new().seconds(seconds)) {
            Ok(time) => time,
            Err(_) => return Err("Could not determine time")
        };
        self.expiration = Some(time);
        return Ok(())
    }

    pub fn is_expired(&self) -> bool {
        let time = ZonedDateTime::now();
        match &self.expiration {
            Some(exp) => exp.timestamp() <= time.timestamp(),
            None => false,
        }
    }
    pub fn get_ttl(&self) -> Option<i64> {
        let expiration = match &self.expiration {
            Some(time) => time,
            None => return None
        };

        let now = ZonedDateTime::now();
        let seconds = expiration.timestamp().as_second() - now.timestamp().as_second();

        Some(seconds.max(0))
    }
}


pub fn build_index() -> Result<LinkedList<Nodes>, io::Error> {
    let mut index: LinkedList<Nodes> = LinkedList::new();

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
            return Ok(index)
        }

        let mut sections: Vec<&str> = line.split(":").collect();
        let first_sections = match sections.first() {
            Some(first_sec) => first_sec,
            None => return Err(io::Error::new(io::ErrorKind::InvalidData, "Could not access first part of db in row"))
        };

        match *first_sections {
            "S" => {
                if sections.len() > 3 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                operations::set_operation(arguments, &mut index, false, false);
            },
            "SH" => {
                if sections.len() > 4 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                operations::hset_operation(arguments.as_str(), &mut index, false);
            },
            "LSA" => {
                if sections.len() > 3 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");

                operations::rpush_operation(arguments.as_str(), &mut index, false);
            },
            "LSP" => {
                if sections.len() > 3 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");

                operations::lpush_operation(arguments.as_str(), &mut index, false);
            },
            "LPOP" => {
                if sections.len() > 2 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                let _ = operations::lpop_operation(arguments.as_str(), &mut index, false);
            },
            "RPOP" => {
                if sections.len() > 2 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                let _ = operations::rpop_operation(arguments.as_str(), &mut index, false);
            },
            "SE" => {
                if sections.len() > 3
                {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "Data is not properly formated, DB curropted"))
                }
                sections.remove(0);
                let expire = match sections.get(1) {
                    Some(exp) => match exp.parse::<i64>() {
                        Ok(expire) => expire,
                        Err(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, "Data is not properly formated, DB curropted"))
                    },
                    None => return Err(io::Error::new(io::ErrorKind::InvalidData, "Data is not properly formated, DB curropted"))
                };

                let ts = match Timestamp::from_second(expire) {
                    Ok(ts) => ts,
                    Err(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, "Data is not properly formated, DB curropted"))
                };

                let temp_ttl = ts - Timestamp::now();
                let ttl = temp_ttl.as_secs();
                
                sections.remove(1);
                let args =  match sections.get(0) {
                    Some(key) => {
                        let trim = key.trim();
                        format!("{trim} {ttl}")
                    },
                    None => return Err(io::Error::new(io::ErrorKind::InvalidData, "Data is not properly formated, DB curropted"))
                };
                match operations::expire_operation(args, &mut index, false) {
                    Ok(_) => (),
                    Err(e) => println!("{e}")
                };
            },
            "DEL" => {
                if sections.len() > 2 {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "DB File corrupted, please delete db file and try again!"));
                }
                sections.remove(0);
                let arguments = sections.join(" ");
                let _ = operations::del_operation(arguments, &mut index, false);
            },
            _ => println!("DB is Corrupted")
        }
    }

    Ok(index)
}

pub fn read_file() -> Result<BufReader<File>, &'static str> {
    let file_exists = match fs::exists(DB_FILE) {
        Ok(exists) => exists,
        Err(_) => return Err("Can not determine if file exists!")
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
    write_to_file(format!("S:{key}:{value}\n").as_str())
}
pub fn write_hset(key: &str, field: &str, value: &str) -> std::io::Result<()> {
    write_to_file(format!("SH:{key}:{field}:{value}\n").as_str())
}

pub fn write_lpush(key: &str, value: &str) -> std::io::Result<()> {
    write_to_file(format!("LSP:{key}:{value}\n").as_str())
}

pub fn write_rpush(key: &str, value: &str) -> std::io::Result<()> {
    write_to_file(format!("LSA:{key}:{value}\n").as_str())
}

pub fn write_lpop(key: &str) -> std::io::Result<()> {
    write_to_file(format!("LPOP:{key}\n").as_str())
}

pub fn write_rpop(key: &str) -> std::io::Result<()> {
    write_to_file(format!("RPOP:{key}\n").as_str())
}

pub fn write_expire(key: &str, value: ZonedDateTime) -> std::io::Result<()> {
    let sec = value.timestamp().as_second();
    write_to_file(format!("SE:{key}:{sec}\n").as_str())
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
