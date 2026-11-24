use std::collections::HashMap;

pub struct Store{
    data: HashMap<Vec<u8>, Vec<u8>>
}

impl Store{
    pub fn new() -> Self {
        Store {
            data: HashMap::new(),
        }
    }

    pub fn put(&mut self, k: Vec<u8>, v: Vec<u8>){
        self.data.insert(k, v);
    }

    pub fn delete(&mut self, k: &[u8]) -> Option<Vec<u8>>{
        self.data.remove(k)
    }

    pub fn get(&self, k: &[u8]) -> Option<&Vec<u8>>{
        self.data.get(k)
    }
}