use cementite::Cementite;

fn main() {
    let mut test_db = Cementite::new();
    
    let key1 = String::from("foo");
    let value1 = String::from("testing");

    let key2 = String::from("bar");
    let value2 = String::from("not-testing");
    let value3 = String::from("not-testing-changed");
    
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
