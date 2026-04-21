use primitive_types::U256;

#[derive(Debug, Clone)]
pub struct Memory {
    pub data: Vec<u8>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
        }
    }

    /// Returns the size of the memory in bytes.
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// Accesses a range of memory bytes.
    pub fn access(&self, offset: usize, size: usize) -> Vec<u8> {
        if size == 0 {
            return Vec::new();
        }

        let mut result = vec![0u8; size];
        for i in 0..size {
            if offset + i < self.data.len() {
                result[i] = self.data[offset + i];
            }
        }
        result
    }

    /// Loads a 32-byte word from memory.
    pub fn load(&mut self, offset: usize) -> (U256, u64) {
        let gas_cost = self.ensure_capacity(offset + 32);
        let bytes = self.access(offset, 32);
        (U256::from_big_endian(&bytes), gas_cost)
    }

    /// Stores a range of bytes in memory.
    pub fn store(&mut self, offset: usize, value: &[u8]) -> u64 {
        let gas_cost = self.ensure_capacity(offset + value.len());
        
        let end = offset + value.len();
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        
        self.data[offset..end].copy_from_slice(value);
        gas_cost
    }

    /// Stores a single byte in memory.
    pub fn store8(&mut self, offset: usize, value: u8) -> u64 {
        let gas_cost = self.ensure_capacity(offset + 1);
        
        if offset >= self.data.len() {
            self.data.resize(offset + 1, 0);
        }
        
        self.data[offset] = value;
        gas_cost
    }

    /// Ensures the memory has enough capacity and calculates expansion gas.
    fn ensure_capacity(&mut self, new_size: usize) -> u64 {
        if new_size <= self.data.len() {
            return 0;
        }

        let old_size = self.data.len();
        let old_cost = calc_memory_gas(old_size);
        let new_cost = calc_memory_gas(new_size);

        // Resize the actual data buffer
        self.data.resize(new_size, 0);

        new_cost - old_cost
    }
}

/// Calculates the total gas cost for a given memory size in bytes.
/// Formula: (memory_size_word ** 2) / 512 + (3 * memory_size_word)
pub fn calc_memory_gas(byte_size: usize) -> u64 {
    if byte_size == 0 {
        return 0;
    }

    let word_size = (byte_size as u64 + 31) / 32;
    let cost = (word_size * word_size) / 512 + (3 * word_size);
    cost
}
