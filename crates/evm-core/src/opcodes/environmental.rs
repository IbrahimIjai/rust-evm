use crate::interpreter::RunState;
use crate::errors::EvmError;
use primitive_types::U256;

pub fn address(state: &mut RunState) -> Result<(), EvmError> {
    // Tutorial version: returns the sender
    state.stack.push(state.env.sender)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn balance(state: &mut RunState) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    // Mock balance
    state.stack.push(U256::from(999999999999u64))?;
    state.pc += 1;
    state.consume_gas(2600); // Mock cold access cost
    Ok(())
}

pub fn origin(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(state.env.origin)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn caller(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(state.env.sender)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn callvalue(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(state.env.call_value)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn calldataload(state: &mut RunState) -> Result<(), EvmError> {
    let i = state.stack.pop()?.as_usize();
    let mut data = [0u8; 32];
    for (j, item) in data.iter_mut().enumerate() {
        if i + j < state.env.calldata.len() {
            *item = state.env.calldata[i + j];
        }
    }
    state.stack.push(U256::from_big_endian(&data))?;
    state.pc += 1;
    state.consume_gas(3);
    Ok(())
}

pub fn calldatasize(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.env.calldata.len()))?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn calldatacopy(state: &mut RunState) -> Result<(), EvmError> {
    let dest_offset = state.stack.pop()?.as_usize();
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let mut data = vec![0u8; size];
    for i in 0..size {
        if offset + i < state.env.calldata.len() {
            data[i] = state.env.calldata[offset + i];
        }
    }

    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(3 + dynamic_gas);
    state.pc += 1;
    Ok(())
}

pub fn codesize(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.code.len()))?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn codecopy(state: &mut RunState) -> Result<(), EvmError> {
    let dest_offset = state.stack.pop()?.as_usize();
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let mut data = vec![0u8; size];
    for i in 0..size {
        if offset + i < state.code.len() {
            data[i] = state.code[offset + i];
        }
    }

    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(3 + dynamic_gas);
    state.pc += 1;
    Ok(())
}

pub fn gasprice(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(state.env.gas_price)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn extcodesize(state: &mut RunState) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    state.stack.push(U256::zero())?; // Mock: no external code
    state.pc += 1;
    state.consume_gas(2600);
    Ok(())
}

pub fn extcodecopy(state: &mut RunState) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    let dest_offset = state.stack.pop()?.as_usize();
    let _offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let data = vec![0u8; size]; // Mock: no code
    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(2600 + dynamic_gas);
    state.pc += 1;
    Ok(())
}

pub fn returndatasize(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.return_data.len()))?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn returndatacopy(state: &mut RunState) -> Result<(), EvmError> {
    let dest_offset = state.stack.pop()?.as_usize();
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let mut data = vec![0u8; size];
    for i in 0..size {
        if offset + i < state.return_data.len() {
            data[i] = state.return_data[offset + i];
        }
    }

    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(3 + dynamic_gas);
    state.pc += 1;
    Ok(())
}

pub fn extcodehash(state: &mut RunState) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    state.stack.push(U256::zero())?; // Mock
    state.pc += 1;
    state.consume_gas(2600);
    Ok(())
}

pub fn blockhash(state: &mut RunState) -> Result<(), EvmError> {
    let _block_number = state.stack.pop()?;
    // Mock blockhash
    let hash = U256::from_str_radix("1cbcfa1ffb1ca1ca8397d4f490194db5fc0543089b9dee43f76cf3f962a185e8", 16).unwrap();
    state.stack.push(hash)?;
    state.pc += 1;
    state.consume_gas(20);
    Ok(())
}

pub fn coinbase(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(state.env.coinbase)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn timestamp(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.env.timestamp))?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}

pub fn prevrandao(state: &mut RunState) -> Result<(), EvmError> {
    state.stack.push(state.env.prevrandao)?;
    state.pc += 1;
    state.consume_gas(2);
    Ok(())
}
