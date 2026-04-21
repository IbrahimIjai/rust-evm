use crate::interpreter::State;
use crate::errors::EvmError;

pub fn sload(state: &mut State) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let (is_warm, value) = state.storage.load(key);
    
    state.stack.push(value)?;
    
    let gas = if is_warm { 100 } else { 2100 };
    state.consume_gas(gas)?;
    
    state.pc += 1;
    Ok(())
}

pub fn sstore(state: &mut State) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let (is_warm, old_value) = state.storage.store(key, value);
    
    let mut base_dynamic_gas = 0;
    if value != old_value {
        if old_value.is_zero() {
            base_dynamic_gas = 20000;
        } else {
            base_dynamic_gas = 2900;
        }
    }
    
    let access_cost = if is_warm { 100 } else { 2100 };
    state.consume_gas(base_dynamic_gas + access_cost)?;
    
    state.pc += 1;
    Ok(())
}

pub fn tload(state: &mut State) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.transient_storage.get(&key).copied().unwrap_or_default();
    
    state.stack.push(value)?;
    state.consume_gas(100)?;
    state.pc += 1;
    Ok(())
}

pub fn tstore(state: &mut State) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    state.transient_storage.insert(key, value);
    state.consume_gas(100)?;
    state.pc += 1;
    Ok(())
}
