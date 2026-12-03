use crate::parser::{
    find_key, find_key_and_value, find_lrange_args, find_multi_get_args, find_multi_set_args,
    find_operation_and_args,
};

#[test]
fn parse_operation_and_args() {
    assert_eq!(
        find_operation_and_args(String::from("SET alpha beta")),
        Ok((String::from("SET"), String::from("alpha beta")))
    );
    assert_eq!(
        find_operation_and_args(String::from("EXIT")),
        Ok((String::from("EXIT"), String::new()))
    );
}

#[test]
fn parse_single_key() {
    assert_eq!(find_key(String::from("alpha")), Ok(String::from("alpha")));
    assert!(find_key(String::from("")).is_err());
    assert!(find_key(String::from("   ")).is_err());
    assert!(find_key(String::from("alpha beta")).is_err());
}

#[test]
fn parse_key_and_value() {
    assert_eq!(
        find_key_and_value(String::from("alpha 42")),
        Ok((String::from("alpha"), String::from("42")))
    );
    assert!(find_key_and_value(String::from("alpha")).is_err());
    assert!(find_key_and_value(String::from("alpha beta gamma")).is_err());
}

#[test]
fn parse_lrange_args() {
    assert_eq!(
        find_lrange_args(String::from("mylist 0 -1")),
        Ok((String::from("mylist"), String::from("0"), String::from("-1")))
    );
    assert!(find_lrange_args(String::from("mylist 0")).is_err());
    assert!(find_lrange_args(String::from("mylist 0 1 2")).is_err());
}

#[test]
fn parse_multi_get_and_set_args() {
    assert_eq!(
        find_multi_get_args(String::from("k1 k2 k3")),
        vec![String::from("k1"), String::from("k2"), String::from("k3")]
    );
    assert_eq!(
        find_multi_set_args(String::from("k1 v1 k2 v2")),
        Ok(vec![
            (String::from("k1"), String::from("v1")),
            (String::from("k2"), String::from("v2")),
        ])
    );
    assert!(find_multi_set_args(String::from("k1 v1 k2")).is_err());
}
