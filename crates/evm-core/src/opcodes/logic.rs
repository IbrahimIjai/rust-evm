use crate::interpreter::RunState;
use crate::errors::EvmError;
use primitive_types::U256;

pub fn lt(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let res = if a < b { U256::one() } else { U256::zero() };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn gt(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let res = if a > b { U256::one() } else { U256::zero() };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn slt(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let a_sign = a.bit(255);
    let b_sign = b.bit(255);

    let res = if a_sign != b_sign {
        if a_sign { U256::one() } else { U256::zero() }
    } else {
        if a < b { U256::one() } else { U256::zero() }
    };

    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn sgt(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let a_sign = a.bit(255);
    let b_sign = b.bit(255);

    let res = if a_sign != b_sign {
        if !a_sign { U256::one() } else { U256::zero() }
    } else {
        if a > b { U256::one() } else { U256::zero() }
    };

    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn eq(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let res = if a == b { U256::one() } else { U256::zero() };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn iszero(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    
    let res = if a.is_zero() { U256::one() } else { U256::zero() };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn and(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    state.stack.push(a & b)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn or(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    state.stack.push(a | b)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn xor(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    state.stack.push(a ^ b)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn not(state: &mut RunState) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    state.stack.push(!a)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn byte(state: &mut RunState) -> Result<(), EvmError> {
    let i = state.stack.pop()?;
    let x = state.stack.pop()?;
    
    if i >= U256::from(32) {
        state.stack.push(U256::zero())?;
    } else {
        let i = i.as_usize();
        let byte = (x >> (8 * (31 - i))) & U256::from(255);
        state.stack.push(byte)?;
    }
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn shl(state: &mut RunState) -> Result<(), EvmError> {
    let shift = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let res = if shift >= U256::from(256) {
        U256::zero()
    } else {
        value << shift.as_usize()
    };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn shr(state: &mut RunState) -> Result<(), EvmError> {
    let shift = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let res = if shift >= U256::from(256) {
        U256::zero()
    } else {
        value >> shift.as_usize()
    };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn sar(state: &mut RunState) -> Result<(), EvmError> {
    let shift = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let is_neg = value.bit(255);
    
    let res = if shift >= U256::from(256) {
        if is_neg { U256::MAX } else { U256::zero() }
    } else {
        let shift = shift.as_usize();
        if is_neg && shift > 0 {
            (value >> shift) | (U256::MAX << (256 - shift))
        } else {
            value >> shift
        }
    };
    
    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}
