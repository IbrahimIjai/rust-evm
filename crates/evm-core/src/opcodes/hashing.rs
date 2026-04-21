use crate::interpreter::State;
use crate::errors::EvmError;
use primitive_types::U256;
use sha3::{Digest, Keccak256};

pub fn sha3(state: &mut State) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let data = state.memory.access(offset, size);
    
    let mut hasher = Keccak256::new();
    hasher.update(&data);
    let result = hasher.finalize();
    
    state.stack.push(U256::from_big_endian(&result))?;
    
    // Keccak cost: 30 + 6 for each word (rounded up)
    let dynamic_gas = 6 * ((size as u64 + 31) / 32);
    state.consume_gas(30 + dynamic_gas)?;
    
    state.pc += 1;
    Ok(())
}
