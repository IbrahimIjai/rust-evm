use crate::stack::Stack;
use crate::memory::Memory;
use crate::errors::EvmError;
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

    pub fn run(&mut self) -> Result<(), EvmError> {
        use crate::opcodes::*;

        while self.pc < self.code.len() && !self.stop_flag {
            let opcode = self.code[self.pc];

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
                    self.stack.push(U256::zero())?;
                    self.pc += 1;
                    self.consume_gas(2);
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

    pub fn consume_gas(&mut self, amount: u64) -> bool {
        if self.gas_left < amount {
            self.gas_left = 0;
            return false;
        }
        self.gas_left -= amount;
        true
    }
}
