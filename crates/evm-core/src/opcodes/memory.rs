use crate::interpreter::State;
use crate::errors::EvmError;

pub fn mload(state: &mut State) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let (value, expansion_cost) = state.memory.load(offset);
    state.stack.push(value)?;
    
    state.consume_gas(3 + expansion_cost)?;
    state.pc += 1;
    Ok(())
}

pub fn mstore(state: &mut State) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let value = state.stack.pop()?;
    
    let bytes = value.to_big_endian();
    let expansion_cost = state.memory.store(offset, &bytes);
    
    state.consume_gas(3 + expansion_cost)?;
    state.pc += 1;
    Ok(())
}

pub fn mstore8(state: &mut State) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let value = state.stack.pop()?;
    
    let byte = [value.low_u32() as u8];
    let expansion_cost = state.memory.store(offset, &byte);
    
    state.consume_gas(3 + expansion_cost)?;
    state.pc += 1;
    Ok(())
}
