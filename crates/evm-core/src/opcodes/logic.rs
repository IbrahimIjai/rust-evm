use crate::interpreter::State;
use crate::errors::EvmError;
use crate::opcodes::arithmetic::u256_to_signed;
use primitive_types::U256;

pub fn lt(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let res = if a < b { U256::one() } else { U256::zero() };
    
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn gt(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let res = if a > b { U256::one() } else { U256::zero() };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn slt(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let (a_sign, a_abs) = u256_to_signed(a);
    let (b_sign, b_abs) = u256_to_signed(b);
    
    let res = if a_sign != b_sign {
        if a_sign { U256::one() } else { U256::zero() }
    } else {
        if a_abs < b_abs {
            if a_sign { U256::zero() } else { U256::one() }
        } else if a_abs > b_abs {
            if a_sign { U256::one() } else { U256::zero() }
        } else {
            U256::zero()
        }
    };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn sgt(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let (a_sign, a_abs) = u256_to_signed(a);
    let (b_sign, b_abs) = u256_to_signed(b);
    
    let res = if a_sign != b_sign {
        if a_sign { U256::zero() } else { U256::one() }
    } else {
        if a_abs > b_abs {
            if a_sign { U256::zero() } else { U256::one() }
        } else if a_abs < b_abs {
            if a_sign { U256::one() } else { U256::zero() }
        } else {
            U256::zero()
        }
    };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn eq(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    let res = if a == b { U256::one() } else { U256::zero() };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn iszero(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    
    let res = if a.is_zero() { U256::one() } else { U256::zero() };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn and(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    state.stack.push(a & b)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn or(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    state.stack.push(a | b)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn xor(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    state.stack.push(a ^ b)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn not(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    state.stack.push(!a)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn byte(state: &mut State) -> Result<(), EvmError> {
    let i = state.stack.pop()?;
    let x = state.stack.pop()?;
    
    if i < U256::from(32) {
        let i = i.as_u32();
        let res = (x >> (8 * (31 - i))) & U256::from(0xFF);
        state.stack.push(res)?;
    } else {
        state.stack.push(U256::zero())?;
    }
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn shl(state: &mut State) -> Result<(), EvmError> {
    let shift = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let res = if shift < U256::from(256) {
        value << shift.as_u32()
    } else {
        U256::zero()
    };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn shr(state: &mut State) -> Result<(), EvmError> {
    let shift = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let res = if shift < U256::from(256) {
        value >> shift.as_u32()
    } else {
        U256::zero()
    };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}

pub fn sar(state: &mut State) -> Result<(), EvmError> {
    let shift = state.stack.pop()?;
    let value = state.stack.pop()?;
    
    let res = if shift < U256::from(256) {
        let shift = shift.as_u32();
        let is_negative = value.bit(255);
        
        let mut res = value >> shift;
        if is_negative {
            let mask = !((U256::one() << (256 - shift)) - 1);
            res |= mask;
        }
        res
    } else {
        if value.bit(255) { !U256::zero() } else { U256::zero() }
    };
    state.stack.push(res)?;
    state.consume_gas(3)?;
    state.pc += 1;
    Ok(())
}
