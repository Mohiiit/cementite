use std::collections::HashMap;

#[derive(Default)]
pub struct Cementite {
    in_memory_map: HashMap<String, String>
}

impl Cementite {
    pub fn new () -> Self {
        Cementite::default()
    }
    pub fn get(&self, key: &str) -> Option<&String> {
        self.in_memory_map.get(key)
    }
    
    pub fn set(&mut self, key: &str, value: &str) -> Option<String> {
        self.in_memory_map.insert(key.to_string(), value.to_string())
    }
    
    pub fn delete(&mut self, key: &str) -> Option<String> {
        self.in_memory_map.remove(key)
    }
}

#[cfg(test)]
mod basic_tests {
    use crate::Cementite;

    #[test]
    fn test_new_function() {
        let test_db = Cementite::new();
        
        assert!(test_db.in_memory_map.len()==0, "the map should be empty at beginging");
    }
    
    #[test]
    fn test_set_works_fine() {
        let mut test_db = Cementite::new();
        let key1 = String::from("key1");
        let value1 = String::from("value1");
        let value2 = String::from("value2");
        
        assert_eq!(test_db.set(&key1, &value1), None);
        assert_eq!(test_db.in_memory_map.get_key_value(&key1), Some((&key1, &value1)));
        
        assert_eq!(test_db.set(&key1, &value2), Some(value1.clone()));
        assert_eq!(test_db.in_memory_map.get_key_value(&key1), Some((&key1, &value2)));
    }
    
    #[test]
    fn test_get_works_fine() {
        let mut test_db = Cementite::new();
        let key1 = String::from("key1");
        let value1 = String::from("value1");
        let value2 = String::from("value2");
        
        test_db.set(&key1, &value1);
        assert_eq!(test_db.get(&key1), Some(&value1));
        
        test_db.set(&key1, &value2);
        assert_eq!(test_db.get(&key1), Some(&value2));
        
        test_db.delete(&key1);
        assert_eq!(test_db.get(&key1), None);
    }
    
    #[test]
    fn test_delete_works_fine() {
        let mut test_db = Cementite::new();
        let key1 = String::from("key1");
        let value1 = String::from("value1");
        
        test_db.set(&key1, &value1);
        assert_eq!(test_db.get(&key1), Some(&value1));
        
        assert_eq!(test_db.delete(&key1), Some(value1));
        assert_eq!(test_db.get(&key1), None);
        
    }
}