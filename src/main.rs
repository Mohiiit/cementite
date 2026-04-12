use cementite::Cementite;
use std::path::PathBuf;

fn main() {
    let mut test_db = Cementite::new(PathBuf::from("./cementite.wal"));
    
    let key1 = b"foo".to_vec();
    let value1 = b"testing".to_vec();

    let key2 = b"bar".to_vec();
    let value2 = b"not-testing".to_vec();
    let value3 = b"not-testing-changed".to_vec();
    
    test_db.set(&key1, &value1);
    test_db.set(&key2, &value2);
    
    let g11 = test_db.get(&key1);
    let g21 = test_db.get(&key2);
    
    assert_eq!(g11, Some(&value1));
    assert_eq!(g21, Some(&value2));
    
    
    test_db.delete(&key1);
    
    let g12 = test_db.get(&key1);
    let g22 = test_db.get(&key2);
    
    assert_eq!(g12, None);
    assert_eq!(g22, Some(&value2));
    
    test_db.set(&key2, &value3);
    
    let g13 = test_db.get(&key1);
    let g23 = test_db.get(&key2);
    
    assert_eq!(g13, None);
    assert_eq!(g23, Some(&value3));

}
