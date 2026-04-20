use crate::interpreter::RunState;
use crate::errors::EvmError;
use primitive_types::U256;

pub fn sload(state: &mut RunState) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.storage.get(&key).copied().unwrap_or(U256::zero());
    
    state.stack.push(value)?;
    
    // Tutorial version gas: 2100 (cold) or 100 (warm)
    state.consume_gas(2100); 
    state.pc += 1;
    Ok(())
}

pub fn sstore(state: &mut RunState) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let old_value = state.storage.insert(key, value).unwrap_or(U256::zero());
    
    let mut base_dynamic_gas = 0;
    if value != old_value {
        if old_value.is_zero() {
            base_dynamic_gas = 20000;
        } else {
            base_dynamic_gas = 2900;
        }
    }
    
    let access_cost = 2100; // Mock: always cold for now
    state.consume_gas(base_dynamic_gas + access_cost);
    
    state.pc += 1;
    Ok(())
}

pub fn tload(state: &mut RunState) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.transient_storage.get(&key).copied().unwrap_or(U256::zero());
    
    state.stack.push(value)?;
    state.consume_gas(100);
    state.pc += 1;
    Ok(())
}

pub fn tstore(state: &mut RunState) -> Result<(), EvmError> {
    let key = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    state.transient_storage.insert(key, value);
    state.consume_gas(100);
    state.pc += 1;
    Ok(())
}
