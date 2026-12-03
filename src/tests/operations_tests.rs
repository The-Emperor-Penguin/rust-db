use std::collections::LinkedList;

use crate::db::Nodes;
use crate::operations::{
    abort_operation, begin_operation, decr_operation, del_operation, expire_operation,
    get_operation, hset_operation, incr_operation, lpop_operation, lpush_operation, rpop_operation,
    rpush_operation, set_operation,
};

#[test]
fn set_get_update_and_delete() {
    let mut db_list: LinkedList<Nodes> = LinkedList::new();

    set_operation(String::from("alpha one"), &mut db_list, false, false);
    assert_eq!(
        get_operation(String::from("alpha"), &mut db_list),
        Ok(String::from("one"))
    );

    set_operation(String::from("alpha two"), &mut db_list, false, false);
    assert_eq!(
        get_operation(String::from("alpha"), &mut db_list),
        Ok(String::from("two"))
    );

    let deleted = del_operation(String::from("alpha"), &mut db_list, false)
        .expect("expected existing key to be deleted");
    assert_eq!(deleted.get_key(), "alpha");
    assert!(get_operation(String::from("alpha"), &mut db_list).is_err());
}

#[test]
fn transaction_abort_restores_modified_and_deletes_new_keys() {
    let mut db_list: LinkedList<Nodes> = LinkedList::new();
    set_operation(String::from("existing original"), &mut db_list, false, false);

    let in_tx = begin_operation(false);
    assert!(in_tx);

    set_operation(String::from("existing updated"), &mut db_list, false, in_tx);
    set_operation(String::from("existing updated_again"), &mut db_list, false, in_tx);
    set_operation(String::from("brand_new temp"), &mut db_list, false, in_tx);

    assert_eq!(
        get_operation(String::from("existing"), &mut db_list),
        Ok(String::from("updated_again"))
    );
    assert_eq!(
        get_operation(String::from("brand_new"), &mut db_list),
        Ok(String::from("temp"))
    );

    let after_abort = abort_operation(&mut db_list, in_tx);
    assert!(!after_abort);
    assert_eq!(
        get_operation(String::from("existing"), &mut db_list),
        Ok(String::from("original"))
    );
    assert!(get_operation(String::from("brand_new"), &mut db_list).is_err());
}

#[test]
fn hash_set_and_update() {
    let mut db_list: LinkedList<Nodes> = LinkedList::new();

    hset_operation("profile name alice", &mut db_list, false);
    hset_operation("profile city austin", &mut db_list, false);
    hset_operation("profile city denver", &mut db_list, false);

    let node = db_list
        .iter()
        .find(|n| n.get_key() == "profile")
        .expect("expected profile hash node to exist");
    assert_eq!(node.get_hash(&String::from("name")), Some(String::from("alice")));
    assert_eq!(node.get_hash(&String::from("city")), Some(String::from("denver")));
}

#[test]
fn list_push_and_pop_order() {
    let mut db_list: LinkedList<Nodes> = LinkedList::new();

    lpush_operation("queue item1", &mut db_list, false);
    lpush_operation("queue item2", &mut db_list, false);
    rpush_operation("queue item3", &mut db_list, false);

    assert_eq!(
        lpop_operation("queue", &mut db_list, false),
        Ok(String::from("item2"))
    );
    assert_eq!(
        rpop_operation("queue", &mut db_list, false),
        Ok(String::from("item3"))
    );
    assert_eq!(
        lpop_operation("queue", &mut db_list, false),
        Ok(String::from("item1"))
    );
    assert!(lpop_operation("queue", &mut db_list, false).is_err());
}

#[test]
fn incr_and_decr_values() {
    let mut db_list: LinkedList<Nodes> = LinkedList::new();

    // Using commit=true avoids writing to data.db during unit tests.
    assert_eq!(incr_operation(String::from("counter"), &mut db_list, true), Ok(1));
    assert_eq!(incr_operation(String::from("counter"), &mut db_list, true), Ok(2));
    assert_eq!(decr_operation(String::from("counter"), &mut db_list, true), Ok(1));

    set_operation(String::from("label hello"), &mut db_list, false, true);
    assert!(incr_operation(String::from("label"), &mut db_list, true).is_err());
    assert!(decr_operation(String::from("label"), &mut db_list, true).is_err());
}

#[test]
fn expire_operation_sets_ttl_and_rejects_negative_when_writing() {
    let mut db_list: LinkedList<Nodes> = LinkedList::new();
    set_operation(String::from("temp value"), &mut db_list, false, false);

    assert_eq!(
        expire_operation(String::from("temp 30"), &mut db_list, false),
        Ok(())
    );
    let node = db_list
        .iter()
        .find(|n| n.get_key() == "temp")
        .expect("expected temp node to exist");
    assert!(node.get_ttl().is_some_and(|ttl| ttl > 0));

    assert!(expire_operation(String::from("missing 30"), &mut db_list, false).is_err());
    assert!(expire_operation(String::from("temp -5"), &mut db_list, true).is_err());
}
