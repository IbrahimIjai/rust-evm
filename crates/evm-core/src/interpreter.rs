use crate::stack::Stack;
use crate::memory::Memory;
use crate::storage::Storage;
use crate::errors::EvmError;
use primitive_types::U256;
use std::collections::HashMap;

pub struct Log {
    pub data: Vec<u8>,
    pub topics: Vec<U256>,
}

/// The EVM State (Machine State + Environmental State).
pub struct State {
    // Machine State (Volatile)
    pub pc: usize,
    pub stack: Stack,
    pub memory: Memory,
    pub gas_left: u64,
    
    // Virtual ROM (Immutable)
    pub program: Vec<u8>,
    
    // World State (Persistent)
    pub storage: Storage,
    pub transient_storage: HashMap<U256, U256>,
    
    // Environment
    pub sender: U256,
    pub origin: U256,
    pub value: U256,
    pub gas_price: U256,
    pub calldata: Vec<u8>,
    pub coinbase: U256,
    pub timestamp: u64,
    pub prevrandao: U256,
    pub chain_id: u64,
    pub base_fee: U256,
    
    // Flags
    pub stop_flag: bool,
    pub revert_flag: bool,
    
    // Results
    pub returndata: Vec<u8>,
    pub logs: Vec<Log>,
}

impl State {
    pub fn new(
        sender: U256,
        program: Vec<u8>,
        gas: u64,
        value: U256,
        calldata: Vec<u8>,
    ) -> Self {
        Self {
            pc: 0,
            stack: Stack::new(),
            memory: Memory::new(),
            gas_left: gas,
            program,
            storage: Storage::new(),
            transient_storage: HashMap::new(),
            sender,
            origin: sender,
            value,
            gas_price: U256::zero(),
            calldata,
            coinbase: U256::zero(),
            timestamp: 0,
            prevrandao: U256::zero(),
            chain_id: 1,
            base_fee: U256::zero(),
            stop_flag: false,
            revert_flag: false,
            returndata: Vec::new(),
            logs: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.pc = 0;
        self.stack = Stack::new();
        self.memory = Memory::new();
        self.storage = Storage::new();
        self.stop_flag = false;
        self.revert_flag = false;
        self.returndata = Vec::new();
        self.logs = Vec::new();
    }

    pub fn peek(&self) -> u8 {
        self.program[self.pc]
    }

    pub fn should_execute_next_opcode(&self) -> bool {
        if self.pc >= self.program.len() { return false; }
        if self.stop_flag { return false; }
        if self.revert_flag { return false; }
        true
    }

    pub fn run(&mut self) -> Result<(), EvmError> {
        use crate::opcodes::*;

        while self.should_execute_next_opcode() {
            let opcode = self.peek();

            match opcode {
                // System
                STOP => system::stop(self)?,
                
                // Math
                ADD => arithmetic::add(self)?,
                MUL => arithmetic::mul(self)?,
                SUB => arithmetic::sub(self)?,
                DIV => arithmetic::div(self)?,
                SDIV => arithmetic::sdiv(self)?,
                MOD => arithmetic::mod_op(self)?,
                SMOD => arithmetic::smod(self)?,
                ADDMOD => arithmetic::addmod(self)?,
                MULMOD => arithmetic::mulmod(self)?,
                EXP => arithmetic::exp(self)?,
                SIGNEXTEND => arithmetic::signextend(self)?,
                
                // Hashing
                SHA3 => hashing::sha3(self)?,

                // Logic/Comparison
                LT => logic::lt(self)?,
                GT => logic::gt(self)?,
                SLT => logic::slt(self)?,
                SGT => logic::sgt(self)?,
                EQ => logic::eq(self)?,
                ISZERO => logic::iszero(self)?,
                AND => logic::and(self)?,
                OR => logic::or(self)?,
                XOR => logic::xor(self)?,
                NOT => logic::not(self)?,
                BYTE => logic::byte(self)?,
                SHL => logic::shl(self)?,
                SHR => logic::shr(self)?,
                SAR => logic::sar(self)?,

                // Environmental
                ADDRESS => environmental::address(self)?,
                BALANCE => environmental::balance(self)?,
                ORIGIN => environmental::origin(self)?,
                CALLER => environmental::caller(self)?,
                CALLVALUE => environmental::callvalue(self)?,
                CALLDATALOAD => environmental::calldataload(self)?,
                CALLDATASIZE => environmental::calldatasize(self)?,
                CALLDATACOPY => environmental::calldatacopy(self)?,
                CODESIZE => environmental::codesize(self)?,
                CODECOPY => environmental::codecopy(self)?,
                GASPRICE => environmental::gasprice(self)?,
                EXTCODESIZE => environmental::extcodesize(self)?,
                EXTCODECOPY => environmental::extcodecopy(self)?,
                RETURNDATASIZE => environmental::returndatasize(self)?,
                RETURNDATACOPY => environmental::returndatacopy(self)?,
                EXTCODEHASH => environmental::extcodehash(self)?,

                // Block
                BLOCKHASH => environmental::blockhash(self)?,
                COINBASE => environmental::coinbase(self)?,
                TIMESTAMP => environmental::timestamp(self)?,
                PREVRANDAO => environmental::prevrandao(self)?,

                // Stack
                POP => stack::pop(self)?,
                
                // PUSH
                PUSH0 => {
                    self.consume_gas(2)?;
                    self.stack.push(U256::zero())?;
                    self.pc += 1;
                }
                op if (PUSH1..=PUSH32).contains(&op) => {
                    let n = (op - PUSH1 + 1) as usize;
                    stack::push(self, n)?;
                }

                // DUP
                op if (DUP1..=DUP16).contains(&op) => {
                    let n = (op - DUP1 + 1) as usize;
                    stack::dup(self, n)?;
                }

                // SWAP
                op if (SWAP1..=SWAP16).contains(&op) => {
                    let n = (op - SWAP1 + 1) as usize;
                    stack::swap(self, n)?;
                }

                // Logging
                op if (LOG0..=LOG4).contains(&op) => {
                    let n = (op - LOG0) as usize;
                    logging::log(self, n)?;
                }

                // Memory
                MLOAD => memory::mload(self)?,
                MSTORE => memory::mstore(self)?,
                MSTORE8 => memory::mstore8(self)?,

                // Storage
                SLOAD => storage::sload(self)?,
                SSTORE => storage::sstore(self)?,
                TLOAD => storage::tload(self)?,
                TSTORE => storage::tstore(self)?,

                // Flow
                JUMP => system::jump(self)?,
                JUMPI => system::jumpi(self)?,
                PC => system::pc(self)?,
                JUMPDEST => system::jumpdest(self)?,
                REVERT => system::revert(self)?,

                _ => return Err(EvmError::InvalidOpcode(opcode, self.pc)),
            }
        }
        Ok(())
    }

    pub fn consume_gas(&mut self, amount: u64) -> Result<(), EvmError> {
        if self.gas_left < amount {
            self.gas_left = 0;
            return Err(EvmError::OutOfGas);
        }
        self.gas_left -= amount;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_push() {
        // PUSH1 0x42
        let program = vec![0x60, 0x42];
        let mut state = State::new(U256::zero(), program, 1000, U256::zero(), vec![]);
        state.run().unwrap();
        
        assert_eq!(state.stack.pop().unwrap(), U256::from(0x42));
    }

    #[test]
    fn test_simple_add() {
        // PUSH1 0x42, PUSH1 0xFF, ADD
        let program = vec![0x60, 0x42, 0x60, 0xFF, 0x01];
        let mut state = State::new(U256::zero(), program, 1000, U256::zero(), vec![]);
        state.run().unwrap();
        
        // 0x42 + 0xFF = 66 + 255 = 321
        assert_eq!(state.stack.pop().unwrap(), U256::from(321));
    }

    #[test]
    fn test_push0() {
        // PUSH0
        let program = vec![0x5F];
        let mut state = State::new(U256::zero(), program, 1000, U256::zero(), vec![]);
        state.run().unwrap();
        
        assert_eq!(state.stack.pop().unwrap(), U256::zero());
    }

    #[test]
    fn test_factorial_loop() {
        /*
        Hand-indexed Bytecode (Memory version):
        00-04: MSTORE(0, 5) -> 60 05 60 00 52
        05-09: MSTORE(32, 1) -> 60 01 60 20 52
        0A:    JUMPDEST (Idx 10)
        0B-0D: MLOAD(0) (Idx 11)
        0E:    ISZERO (Idx 14)
        0F-10: PUSH1 29 (Idx 15) -> Exit is at 41 (0x29)
        11:    JUMPI (Idx 17)
        12-14: MLOAD(0) (Idx 18)
        15-17: MLOAD(32) (Idx 21)
        18:    MUL (Idx 24)
        19-1B: MSTORE(32, ...) (Idx 25)
        1C-1E: MLOAD(0) (Idx 28)
        1F-20: PUSH1 1 (Idx 31)
        21:    SWAP1 (Idx 33)
        22:    SUB (Idx 34)
        23-25: MSTORE(0, ...) (Idx 35)
        26-27: PUSH1 0A (Idx 38)
        28:    JUMP (Idx 40)
        29:    JUMPDEST (Idx 41)
        2A-2C: MLOAD(32) (Idx 42)
        */
        let program = vec![
            0x60, 0x05, 0x60, 0x00, 0x52,       // 00
            0x60, 0x01, 0x60, 0x20, 0x52,       // 05
            0x5B,                               // 0A
            0x60, 0x00, 0x51,                   // 0B
            0x15,                               // 0E
            0x60, 0x29,                         // 0F
            0x57,                               // 11
            0x60, 0x00, 0x51,                   // 12
            0x60, 0x20, 0x51,                   // 15
            0x02,                               // 18
            0x60, 0x20, 0x52,                   // 19
            0x60, 0x00, 0x51,                   // 1C
            0x60, 0x01,                         // 1F
            0x90,                               // 21
            0x03,                               // 22
            0x60, 0x00, 0x52,                   // 23
            0x60, 0x0A,                         // 26
            0x56,                               // 28
            0x5B,                               // 29
            0x60, 0x20, 0x51                    // 2A
        ];
        
        let mut state = State::new(U256::zero(), program, 10000, U256::zero(), vec![]);
        state.run().unwrap();
        
        assert_eq!(state.stack.pop().unwrap(), U256::from(120));
    }
}
