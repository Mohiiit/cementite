use std::{collections::HashMap, io::Write, path::PathBuf};

pub struct Cementite {
    in_memory_map: HashMap<Vec<u8>, Vec<u8>>,
    wal_path: PathBuf,
}

impl Cementite {
    pub fn new (path: PathBuf) -> Self {
        let mut this = Cementite {
            in_memory_map: HashMap::default(),
            wal_path: path,
        };
        this.build_from_wal();
        this
    }
    
    pub fn get(&self, key: &[u8]) -> Option<&Vec<u8>> {
        self.in_memory_map.get(key)
    }
    
    pub fn set(&mut self, key: &[u8], value: &[u8]) -> Option<Vec<u8>> {
        self.wal_set(key, value);
        self.only_map_set(key, value)
    }
    
    fn only_map_set(&mut self, key: &[u8], value: &[u8]) -> Option<Vec<u8>> {
        self.in_memory_map.insert(key.to_vec(), value.to_vec())
    }
    
    pub fn delete(&mut self, key: &[u8]) -> Option<Vec<u8>> {
        self.wal_delete(key);
        self.only_map_delete(key)
    }
    
    fn only_map_delete(&mut self, key: &[u8]) -> Option<Vec<u8>> {
        self.in_memory_map.remove(key)
    }
    
    pub fn wal_set(&self, key: &[u8], value: &[u8]) {
        let mut wal_file = std::fs::OpenOptions::new().create(true).append(true).open(&self.wal_path).unwrap();
        wal_file.write_all(&self.encode_wal_entry(key, value)).unwrap();
    }
    
    pub fn wal_delete(&self, key: &[u8]) {
        let mut wal_file = std::fs::OpenOptions::new().create(true).append(true).open(&self.wal_path).unwrap();
        wal_file.write_all(&self.encode_wal_entry(key, &[])).unwrap();
    }
    
    pub fn build_from_wal(&mut self) {
        if !self.wal_path.exists() {
            return;
        }
        let wal_bytes = std::fs::read(&self.wal_path).unwrap();
        let mut index = 0;
        while index < wal_bytes.len() {
            let key_length: u32 = u32::from_be_bytes(wal_bytes[index..index+4].try_into().unwrap());
            index+=4;
            let key = &wal_bytes[index..index+key_length as usize];
            index+=key_length as usize;
            let value_length: u32 = u32::from_be_bytes(wal_bytes[index..index+4].try_into().unwrap());
            index+=4;
            let value = &wal_bytes[index..index+value_length as usize];
            index+=value_length as usize;
            
            if value_length == 0 {
                self.only_map_delete(key);
            } else {
                self.only_map_set(&key, &value);
            }
        }
    }
    
    pub fn encode_wal_entry(&self, key: &[u8], value: &[u8]) -> Vec<u8> {
        let mut final_entry: Vec<u8> = Vec::new();
        final_entry.extend_from_slice(&(key.len() as u32).to_be_bytes());
        final_entry.extend_from_slice(key);
        final_entry.extend_from_slice(&(value.len() as u32).to_be_bytes());
        final_entry.extend_from_slice(value);
        final_entry
    }
}

#[cfg(test)]
mod basic_tests {
    use crate::Cementite;
    use std::path::PathBuf;

    fn temp_wal_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("cementite_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.wal", name));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn test_new_function() {
        let test_db = Cementite::new(temp_wal_path("test_new"));
        assert!(test_db.in_memory_map.len() == 0, "the map should be empty at beginging");
    }

    #[test]
    fn test_set_works_fine() {
        let mut test_db = Cementite::new(temp_wal_path("test_set"));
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
        let mut test_db = Cementite::new(temp_wal_path("test_get"));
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
        let mut test_db = Cementite::new(temp_wal_path("test_delete"));
        let key1 = b"key1";
        let value1 = b"value1".to_vec();

        test_db.set(key1, &value1);
        assert_eq!(test_db.get(key1), Some(&value1));

        assert_eq!(test_db.delete(key1), Some(value1));
        assert_eq!(test_db.get(key1), None);
    }
}

#[cfg(test)]
mod wal_tests {
    use crate::Cementite;
    use std::path::PathBuf;

    fn temp_wal_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("cementite_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.wal", name));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn test_wal_rebuilds_state() {
        let path = temp_wal_path("wal_rebuild");

        {
            let mut db = Cementite::new(path.clone());
            db.set(b"key1", b"value1");
            db.set(b"key2", b"value2");
        }

        let db2 = Cementite::new(path);
        assert_eq!(db2.get(b"key1"), Some(&b"value1".to_vec()));
        assert_eq!(db2.get(b"key2"), Some(&b"value2".to_vec()));
    }

    #[test]
    fn test_wal_rebuilds_after_overwrite() {
        let path = temp_wal_path("wal_overwrite");

        {
            let mut db = Cementite::new(path.clone());
            db.set(b"key1", b"old");
            db.set(b"key1", b"new");
        }

        let db2 = Cementite::new(path);
        assert_eq!(db2.get(b"key1"), Some(&b"new".to_vec()));
    }

    #[test]
    fn test_wal_rebuilds_after_delete() {
        let path = temp_wal_path("wal_delete");

        {
            let mut db = Cementite::new(path.clone());
            db.set(b"key1", b"value1");
            db.set(b"key2", b"value2");
            db.delete(b"key1");
        }

        let db2 = Cementite::new(path);
        assert_eq!(db2.get(b"key1"), None);
        assert_eq!(db2.get(b"key2"), Some(&b"value2".to_vec()));
    }

    #[test]
    fn test_wal_empty_on_fresh_start() {
        let path = temp_wal_path("wal_fresh");
        let db = Cementite::new(path);
        assert_eq!(db.get(b"anything"), None);
    }

    #[test]
    fn test_wal_complex_lifecycle() {
        let path = temp_wal_path("wal_complex");

        // Session 1: set key1 multiple times, set key2
        {
            let mut db = Cementite::new(path.clone());
            db.set(b"key1", b"v1");
            db.set(b"key1", b"v2");
            db.set(b"key1", b"v3");
            db.set(b"key2", b"alive");
        }

        // Session 2: rebuild, verify, delete key1, set it again, delete again
        {
            let mut db = Cementite::new(path.clone());
            assert_eq!(db.get(b"key1"), Some(&b"v3".to_vec()));
            assert_eq!(db.get(b"key2"), Some(&b"alive".to_vec()));

            db.delete(b"key1");
            assert_eq!(db.get(b"key1"), None);

            db.set(b"key1", b"v4");
            assert_eq!(db.get(b"key1"), Some(&b"v4".to_vec()));

            db.delete(b"key1");
            assert_eq!(db.get(b"key1"), None);
        }

        // Session 3: rebuild from full WAL history, key1 should be gone, key2 still there
        {
            let db = Cementite::new(path.clone());
            assert_eq!(db.get(b"key1"), None);
            assert_eq!(db.get(b"key2"), Some(&b"alive".to_vec()));
        }

        // Session 4: set key1 back, overwrite key2
        {
            let mut db = Cementite::new(path.clone());
            db.set(b"key1", b"resurrected");
            db.set(b"key2", b"changed");
        }

        // Session 5: final rebuild, both keys should reflect latest state
        {
            let db = Cementite::new(path);
            assert_eq!(db.get(b"key1"), Some(&b"resurrected".to_vec()));
            assert_eq!(db.get(b"key2"), Some(&b"changed".to_vec()));
        }
    }
}