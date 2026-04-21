use crate::interpreter::State;
use crate::errors::EvmError;
use primitive_types::{U256, U512};

pub fn u256_to_signed(value: U256) -> (bool, U256) {
    let sign = value.bit(255);
    let abs = if sign {
        (U256::MAX - value).overflowing_add(U256::one()).0
    } else {
        value
    };
    (sign, abs)
}

pub fn add(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    state.stack.push(a.overflowing_add(b).0)?;
    state.pc += 1;
    state.consume_gas(3)?;
    Ok(())
}

pub fn mul(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    state.stack.push(a.overflowing_mul(b).0)?;
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}

pub fn sub(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    state.stack.push(a.overflowing_sub(b).0)?;
    state.pc += 1;
    state.consume_gas(3)?;
    Ok(())
}

pub fn div(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    if b.is_zero() {
        state.stack.push(U256::zero())?;
    } else {
        state.stack.push(a / b)?;
    }
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}

pub fn sdiv(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    if b.is_zero() {
        state.stack.push(U256::zero())?;
        state.pc += 1;
        state.consume_gas(5)?;
        return Ok(());
    }

    let a_sign = a.bit(255);
    let b_sign = b.bit(255);

    let a_abs = if a_sign { (U256::MAX - a).overflowing_add(U256::one()).0 } else { a };
    let b_abs = if b_sign { (U256::MAX - b).overflowing_add(U256::one()).0 } else { b };

    let res_abs = a_abs / b_abs;
    let res_sign = a_sign ^ b_sign;

    let res = if res_sign {
        if res_abs.is_zero() {
            U256::zero()
        } else {
            (U256::MAX - res_abs).overflowing_add(U256::one()).0
        }
    } else {
        res_abs
    };

    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}

pub fn mod_op(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    if b.is_zero() {
        state.stack.push(U256::zero())?;
    } else {
        state.stack.push(a % b)?;
    }
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}

pub fn smod(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    
    if b.is_zero() {
        state.stack.push(U256::zero())?;
        state.pc += 1;
        state.consume_gas(5)?;
        return Ok(());
    }

    let a_sign = a.bit(255);
    let b_sign = b.bit(255);

    let a_abs = if a_sign { (U256::MAX - a).overflowing_add(U256::one()).0 } else { a };
    let b_abs = if b_sign { (U256::MAX - b).overflowing_add(U256::one()).0 } else { b };

    let res_abs = a_abs % b_abs;

    let res = if a_sign {
        if res_abs.is_zero() {
            U256::zero()
        } else {
            (U256::MAX - res_abs).overflowing_add(U256::one()).0
        }
    } else {
        res_abs
    };

    state.stack.push(res)?;
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}

pub fn addmod(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    let n = state.stack.pop()?;
    
    if n.is_zero() {
        state.stack.push(U256::zero())?;
    } else {
        let sum = U512::from(a) + U512::from(b);
        let res = sum % U512::from(n);
        let res_bytes = res.to_big_endian();
        state.stack.push(U256::from_big_endian(&res_bytes[32..]))?;
    }
    state.pc += 1;
    state.consume_gas(8)?;
    Ok(())
}

pub fn mulmod(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let b = state.stack.pop()?;
    let n = state.stack.pop()?;
    
    if n.is_zero() {
        state.stack.push(U256::zero())?;
    } else {
        let prod = U512::from(a) * U512::from(b);
        let res = prod % U512::from(n);
        let res_bytes = res.to_big_endian();
        state.stack.push(U256::from_big_endian(&res_bytes[32..]))?;
    }
    state.pc += 1;
    state.consume_gas(8)?;
    Ok(())
}

pub fn exp(state: &mut State) -> Result<(), EvmError> {
    let a = state.stack.pop()?;
    let exponent = state.stack.pop()?;
    
    let gas = 10 + (50 * size_in_bytes(exponent) as u64);
    
    state.stack.push(a.pow(exponent))?;
    state.pc += 1;
    state.consume_gas(gas)?;
    Ok(())
}

fn size_in_bytes(n: U256) -> usize {
    if n.is_zero() {
        return 0;
    }
    (n.bits() + 7) / 8
}

pub fn signextend(state: &mut State) -> Result<(), EvmError> {
    let b = state.stack.pop()?;
    let x = state.stack.pop()?;
    
    if b < U256::from(32) {
        let b = b.as_usize();
        let bit_index = b * 8 + 7;
        let mask = (U256::one() << bit_index) - U256::one();
        let sign_bit = x.bit(bit_index);
        
        let res = if sign_bit {
            x | !mask
        } else {
            x & mask
        };
        state.stack.push(res)?;
    } else {
        state.stack.push(x)?;
    }
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}
