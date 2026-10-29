use std::collections::LinkedList;

struct Nodes {
    key: String,
    value: String,
}



pub fn build_index() {
    let mut list: LinkedList<Nodes> = LinkedList::new();
    list.push_front(Nodes { key: String::from("test"), value: String::from("value") });
}


//Create db file
//Setup db structure
//Functions to access db structure
//Read db file
