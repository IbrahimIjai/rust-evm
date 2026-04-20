use crate::interpreter::RunState;
use crate::errors::EvmError;
use crate::opcodes::JUMPDEST as JUMPDEST_BYTE;
use primitive_types::U256;

pub fn stop(state: &mut RunState) -> Result<(), EvmError> {
    state.stop_flag = true;
    Ok(())
}

pub fn jump(state: &mut RunState) -> Result<(), EvmError> {
    let counter = state.stack.pop()?.as_usize();
    
    if counter >= state.code.len() || state.code[counter] != JUMPDEST_BYTE {
        return Err(EvmError::InvalidJump(counter));
    }
    
    state.pc = counter;
    state.consume_gas(8);
    Ok(())
}

pub fn jumpi(state: &mut RunState) -> Result<(), EvmError> {
    let counter = state.stack.pop()?.as_usize();
    let b = state.stack.pop()?;
    
    if !b.is_zero() {
        if counter >= state.code.len() || state.code[counter] != JUMPDEST_BYTE {
            return Err(EvmError::InvalidJump(counter));
        }
        state.pc = counter;
    } else {
        state.pc += 1;
    }
    
    state.consume_gas(10);
    Ok(())
}

pub fn pc(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.pc))?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn jumpdest(state: &mut RunState) -> Result<(), EvmError> {
    state.pc += 1;
    state.consume_gas(1);
    Ok(())
}

pub fn revert(state: &mut RunState) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();
    
    state.return_data = state.memory.access(offset, size);
    state.stop_flag = true;
    state.revert_flag = true;
    
    state.pc += 1;
    state.consume_gas(0);
    Ok(())
}
