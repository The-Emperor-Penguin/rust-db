use crate::db::Nodes;

#[test]
fn node_update_and_rollback_preserves_original_committed_value() {
    let mut node = Nodes::new(String::from("alpha"), String::from("v1"), false);
    assert!(!node.to_commit());

    node.update(String::from("alpha"), String::from("v2"), true);
    assert!(node.to_commit());
    assert_eq!(node.get_value(), "v2");

    // Second update in the same transaction must keep v1 as old_val.
    node.update(String::from("alpha"), String::from("v3"), true);
    assert_eq!(node.get_value(), "v3");

    assert!(node.rollback());
    assert_eq!(node.get_value(), "v1");
    assert!(!node.to_commit());
}

#[test]
fn node_clear_old_val_prevents_rollback_after_commit() {
    let mut node = Nodes::new(String::from("alpha"), String::from("v1"), false);
    node.update(String::from("alpha"), String::from("v2"), true);
    node.set_commit(false);
    node.clear_old_val();

    assert!(!node.rollback());
    assert_eq!(node.get_value(), "v2");
}

#[test]
fn node_hash_operations() {
    let mut node = Nodes::new_hash(String::from("user"));
    node.update_hash(String::from("name"), String::from("alice"));
    node.update_hash(String::from("role"), String::from("admin"));
    node.update_hash(String::from("role"), String::from("owner"));

    assert_eq!(node.get_hash(&String::from("name")), Some(String::from("alice")));
    assert_eq!(node.get_hash(&String::from("role")), Some(String::from("owner")));
    assert_eq!(node.get_hash(&String::from("missing")), None);
}

#[test]
fn node_list_operations() {
    let mut node = Nodes::new_list(String::from("tasks"));
    assert!(node.list_exists());
    assert_eq!(node.prepend_list(String::from("first")), Ok(()));
    assert_eq!(node.prepend_list(String::from("front")), Ok(()));
    assert_eq!(node.append_list(String::from("back")), Ok(()));

    assert_eq!(node.pop_front_list(), Some(String::from("front")));
    assert_eq!(node.pop_back_list(), Some(String::from("back")));
    assert_eq!(node.pop_front_list(), Some(String::from("first")));
    assert_eq!(node.pop_front_list(), None);
}

#[test]
fn node_expiration_and_ttl() {
    let mut node = Nodes::new(String::from("session"), String::from("active"), false);
    assert!(!node.is_expired());
    assert_eq!(node.get_ttl(), None);

    assert_eq!(node.set_expire(60), Ok(()));
    assert!(!node.is_expired());
    assert!(node.get_ttl().is_some_and(|ttl| ttl > 0));

    assert_eq!(node.set_expire(-1), Ok(()));
    assert!(node.is_expired());
    assert_eq!(node.get_ttl(), Some(0));
}
