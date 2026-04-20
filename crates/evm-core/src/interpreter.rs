use crate::stack::Stack;
use primitive_types::U256;
use std::collections::HashMap;

/// Global environment for the transaction and block.
pub struct Env {
    pub sender: U256,
    pub origin: U256,
    pub call_value: U256,
    pub gas_price: U256,
    pub calldata: Vec<u8>,
    pub timestamp: u64,
    pub number: u64,
    pub coinbase: U256,
    pub prevrandao: U256,
    pub chain_id: u64,
    pub base_fee: U256,
}

impl Env {
    pub fn mock() -> Self {
        Self {
            sender: U256::from_str_radix("0x414b60745072088d013721b4a28a0559b1A9d213", 16).unwrap(),
            origin: U256::from_str_radix("0x414b60745072088d013721b4a28a0559b1A9d213", 16).unwrap(),
            call_value: U256::zero(),
            gas_price: U256::zero(),
            calldata: Vec::new(),
            timestamp: 1625097600,
            number: 1234567,
            coinbase: U256::from_str_radix("0x5B38Da6a701c568545dCfcB03FcB875f56beddC4", 16).unwrap(),
            prevrandao: U256::from(12345),
            chain_id: 1,
            base_fee: U256::zero(),
        }
    }
}

pub struct Memory {
    pub data: Vec<u8>,
}

impl Memory {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn access(&self, offset: usize, size: usize) -> Vec<u8> {
        let mut result = vec![0u8; size];
        for i in 0..size {
            if offset + i < self.data.len() {
                result[i] = self.data[offset + i];
            }
        }
        result
    }

    pub fn load(&mut self, offset: usize) -> U256 {
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            if offset + i < self.data.len() {
                bytes[i] = self.data[offset + i];
            }
        }
        U256::from_big_endian(&bytes)
    }

    pub fn store(&mut self, offset: usize, data: &[u8]) -> u64 {
        let end = offset + data.len();
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[offset..end].copy_from_slice(data);
        0 // Mock expansion cost
    }

    pub fn store8(&mut self, offset: usize, value: u8) -> u64 {
        if offset >= self.data.len() {
            self.data.resize(offset + 1, 0);
        }
        self.data[offset] = value;
        0
    }
}

pub struct Log {
    pub data: Vec<u8>,
    pub topics: Vec<U256>,
}

/// Represents the state of the EVM during execution of a single frame.
pub struct RunState {
    pub stack: Stack,
    pub pc: usize,
    pub gas_left: u64,
    pub stop_flag: bool,
    pub revert_flag: bool,
    pub code: Vec<u8>,
    pub return_data: Vec<u8>,
    pub env: Env,
    pub memory: Memory,
    pub storage: HashMap<U256, U256>,
    pub transient_storage: HashMap<U256, U256>,
    pub logs: Vec<Log>,
}

impl RunState {
    pub fn new(code: Vec<u8>, gas_limit: u64, env: Env) -> Self {
        Self {
            stack: Stack::new(),
            pc: 0,
            gas_left: gas_limit,
            stop_flag: false,
            revert_flag: false,
            code,
            return_data: Vec::new(),
            env,
            memory: Memory::new(),
            storage: HashMap::new(),
            transient_storage: HashMap::new(),
            logs: Vec::new(),
        }
    }

    pub fn consume_gas(&mut self, amount: u64) -> bool {
        if self.gas_left < amount {
            self.gas_left = 0;
            return false;
        }
        self.gas_left -= amount;
        true
    }
}
