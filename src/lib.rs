use std::collections::HashMap;

#[derive(Default)]
pub struct Cementite {
    in_memory_map: HashMap<Vec<u8>, Vec<u8>>
}

impl Cementite {
    pub fn new () -> Self {
        Cementite::default()
    }
    pub fn get(&self, key: &[u8]) -> Option<&Vec<u8>> {
        self.in_memory_map.get(key)
    }
    
    pub fn set(&mut self, key: &[u8], value: &[u8]) -> Option<Vec<u8>> {
        self.in_memory_map.insert(key.to_vec(), value.to_vec())
    }
    
    pub fn delete(&mut self, key: &[u8]) -> Option<Vec<u8>> {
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
        let key1 = b"key1";
        let value1 = b"value1".to_vec();
        let value2 = b"value2".to_vec();

        assert_eq!(test_db.set(key1, &value1), None);
        assert_eq!(test_db.get(key1), Some(&value1));

        assert_eq!(test_db.set(key1, &value2), Some(value1.clone()));
        assert_eq!(test_db.get(key1), Some(&value2));
    }

    #[test]
    fn test_get_works_fine() {
        let mut test_db = Cementite::new();
        let key1 = b"key1";
        let value1 = b"value1".to_vec();
        let value2 = b"value2".to_vec();

        test_db.set(key1, &value1);
        assert_eq!(test_db.get(key1), Some(&value1));

        test_db.set(key1, &value2);
        assert_eq!(test_db.get(key1), Some(&value2));

        test_db.delete(key1);
        assert_eq!(test_db.get(key1), None);
    }

    #[test]
    fn test_delete_works_fine() {
        let mut test_db = Cementite::new();
        let key1 = b"key1";
        let value1 = b"value1".to_vec();

        test_db.set(key1, &value1);
        assert_eq!(test_db.get(key1), Some(&value1));

        assert_eq!(test_db.delete(key1), Some(value1));
        assert_eq!(test_db.get(key1), None);
    }
}