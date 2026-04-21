use crate::interpreter::RunState;
use crate::errors::EvmError;

pub fn mload(state: &mut RunState) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let (value, gas_cost) = state.memory.load(offset);
    state.stack.push(value)?;
    
    state.pc += 1;
    state.consume_gas(3 + gas_cost); // Base gas + expansion cost
    Ok(())
}

pub fn mstore(state: &mut RunState) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let value = state.stack.pop()?;
    
    let bytes = value.to_big_endian();
    let gas_cost = state.memory.store(offset, &bytes);
    
    state.pc += 1;
    state.consume_gas(3 + gas_cost);
    Ok(())
}

pub fn mstore8(state: &mut RunState) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let value = state.stack.pop()?;
    
    let byte = (value.low_u64() & 0xff) as u8;
    let gas_cost = state.memory.store8(offset, byte);
    
    state.pc += 1;
    state.consume_gas(3 + gas_cost);
    Ok(())
}
