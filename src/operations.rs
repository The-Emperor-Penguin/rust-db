pub fn run_operation(op: &str, argumnets: &str) -> Result<(), &'static str> {
    // Based on operation run the following function
    match op {
        "SET" => set_operation(argumnets),
        "GET" => get_operation(argumnets),
        "DEL" => del_operation(argumnets),
        "EXISTS" => exists_operation(argumnets),
        "MSET" => mset_operation(argumnets),
        "MGET" => mget_operation(argumnets),
        "EXPIRE" => expire_operation(argumnets),
        "TTL" => ttl_operation(argumnets),
        "RANGE" => range_operation(argumnets),
        "BEGIN" => begin_operation(argumnets),
        "COMMIT" => commit_operation(argumnets),
        "ABORT" => abort_operation(argumnets),
        "HSET" => hset_operation(argumnets),
        "HGET" => hget_operation(argumnets),
        "HGETALL" => hgetall_operation(argumnets),
        "LPUSH" => lpush_operation(argumnets),
        "RPUSH" => rpush_operation(argumnets),
        "LRANGE" => lrange_operation(argumnets),
        "INCR" => incr_operation(argumnets),
        "DECR" => decr_operation(argumnets),
        "FLUSHDB" => flushdb_operation(argumnets),
        _ => return Err("Command not Found!"),
    }
    Ok(())
}

fn set_operation(argumnets: &str) {}
fn get_operation(argumnets: &str) {}
fn del_operation(argumnets: &str) {}
fn exists_operation(argumnets: &str) {}
fn mset_operation(argumnets: &str) {}
fn mget_operation(argumnets: &str) {}
fn expire_operation(argumnets: &str) {}
fn ttl_operation(argumnets: &str) {}
fn range_operation(argumnets: &str) {}
fn begin_operation(argumnets: &str) {}
fn commit_operation(argumnets: &str) {}
fn abort_operation(argumnets: &str) {}
fn hset_operation(argumnets: &str) {}
fn hget_operation(argumnets: &str) {}
fn hgetall_operation(argumnets: &str) {}
fn lpush_operation(argumnets: &str) {}
fn rpush_operation(argumnets: &str) {}
fn lrange_operation(argumnets: &str) {}
fn incr_operation(argumnets: &str) {}
fn decr_operation(argumnets: &str) {}
fn flushdb_operation(argumnets: &str) {}
