use crate::interpreter::RunState;
use crate::errors::EvmError;
use primitive_types::U256;

pub fn pop(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.pop()?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn push(state: &mut RunState, n: usize) -> Result<(), EvmError> {
    state.pc += 1;
    let mut bytes = [0u8; 32];
    for i in 0..n {
        if state.pc + i < state.code.len() {
            bytes[31 - (n - 1) + i] = state.code[state.pc + i];
        }
    }
    state.stack.push(U256::from_big_endian(&bytes))?;
    state.pc += n;
    state.consume_gas(3);
    Ok(())
}

pub fn dup(state: &mut RunState, n: usize) -> Result<(), EvmError> {
    state.stack.dup(n)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn swap(state: &mut RunState, n: usize) -> Result<(), EvmError> {
    state.stack.swap(n)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}
