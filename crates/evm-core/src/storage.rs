use primitive_types::U256;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct Storage {
    data: HashMap<U256, U256>,
    cache: HashSet<U256>,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
            cache: HashSet::new(),
        }
    }

    /// Loads a value from storage and returns (is_warm, value).
    pub fn load(&mut self, key: U256) -> (bool, U256) {
        let is_warm = self.cache.contains(&key);
        
        if !is_warm {
            self.cache.insert(key);
        }

        let value = self.data.get(&key).copied().unwrap_or(U256::zero());
        (is_warm, value)
    }

    /// Stores a value in storage and returns (is_warm, old_value).
    pub fn store(&mut self, key: U256, value: U256) -> (bool, U256) {
        let is_warm = self.cache.contains(&key);
        
        if !is_warm {
            self.cache.insert(key);
        }

        let old_value = self.data.insert(key, value).unwrap_or(U256::zero());
        (is_warm, old_value)
    }

    /// Checks if a key is warm without modifying the cache.
    pub fn is_warm(&self, key: &U256) -> bool {
        self.cache.contains(key)
    }

    /// Adds a key to the warm cache (e.g., for EIP-2929 access lists).
    pub fn mark_warm(&mut self, key: U256) {
        self.cache.insert(key);
    }
}
