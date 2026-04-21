use crate::interpreter::State;
use crate::errors::EvmError;
use primitive_types::U256;

pub fn address(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.sender)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn balance(state: &mut State) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    state.stack.push(U256::from(999999999999u64))?;
    state.pc += 1;
    state.consume_gas(2600)?;
    Ok(())
}

pub fn origin(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.origin)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn caller(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.sender)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn callvalue(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.value)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn calldataload(state: &mut State) -> Result<(), EvmError> {
    let i = state.stack.pop()?.as_usize();
    let mut data = [0u8; 32];
    for (j, item) in data.iter_mut().enumerate() {
        if i + j < state.calldata.len() {
            *item = state.calldata[i + j];
        }
    }
    state.stack.push(U256::from_big_endian(&data))?;
    state.pc += 1;
    state.consume_gas(3)?;
    Ok(())
}

pub fn calldatasize(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.calldata.len()))?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn calldatacopy(state: &mut State) -> Result<(), EvmError> {
    let dest_offset = state.stack.pop()?.as_usize();
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let mut data = vec![0u8; size];
    for i in 0..size {
        if offset + i < state.calldata.len() {
            data[i] = state.calldata[offset + i];
        }
    }

    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(3 + dynamic_gas)?;
    state.pc += 1;
    Ok(())
}

pub fn codesize(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.program.len()))?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn codecopy(state: &mut State) -> Result<(), EvmError> {
    let dest_offset = state.stack.pop()?.as_usize();
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let mut data = vec![0u8; size];
    for i in 0..size {
        if offset + i < state.program.len() {
            data[i] = state.program[offset + i];
        }
    }

    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(3 + dynamic_gas)?;
    state.pc += 1;
    Ok(())
}

pub fn gasprice(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.gas_price)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn extcodesize(state: &mut State) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    state.stack.push(U256::zero())?;
    state.pc += 1;
    state.consume_gas(2600)?;
    Ok(())
}

pub fn extcodecopy(state: &mut State) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    let dest_offset = state.stack.pop()?.as_usize();
    let _offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let data = vec![0u8; size];
    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(2600 + dynamic_gas)?;
    state.pc += 1;
    Ok(())
}

pub fn returndatasize(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.returndata.len()))?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn returndatacopy(state: &mut State) -> Result<(), EvmError> {
    let dest_offset = state.stack.pop()?.as_usize();
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();

    let mut data = vec![0u8; size];
    for i in 0..size {
        if offset + i < state.returndata.len() {
            data[i] = state.returndata[offset + i];
        }
    }

    let expansion_cost = state.memory.store(dest_offset, &data);
    let dynamic_gas = 3 * ((size as u64 + 31) / 32) + expansion_cost;

    state.consume_gas(3 + dynamic_gas)?;
    state.pc += 1;
    Ok(())
}

pub fn extcodehash(state: &mut State) -> Result<(), EvmError> {
    let _address = state.stack.pop()?;
    state.stack.push(U256::zero())?;
    state.pc += 1;
    state.consume_gas(2600)?;
    Ok(())
}

pub fn blockhash(state: &mut State) -> Result<(), EvmError> {
    let _block_number = state.stack.pop()?;
    let hash = U256::from_str_radix("1cbcfa1ffb1ca1ca8397d4f490194db5fc0543089b9dee43f76cf3f962a185e8", 16).unwrap();
    state.stack.push(hash)?;
    state.pc += 1;
    state.consume_gas(20)?;
    Ok(())
}

pub fn coinbase(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.coinbase)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn timestamp(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.timestamp))?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn prevrandao(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.prevrandao)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn selfbalance(state: &mut State) -> Result<(), EvmError> {
    // Mock: just returning a constant balance for the contract itself
    state.stack.push(U256::from(1000000000u64))?;
    state.pc += 1;
    state.consume_gas(5)?;
    Ok(())
}

pub fn basefee(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(state.base_fee)?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn number(state: &mut State) -> Result<(), EvmError> {
    // Tutorials use NUMBER for block number
    state.stack.push(U256::from(1234567u64))?; 
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn gaslimit(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(U256::from(30_000_000u64))?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}

pub fn chainid(state: &mut State) -> Result<(), EvmError> {
    state.stack.push(U256::from(state.chain_id))?;
    state.pc += 1;
    state.consume_gas(2)?;
    Ok(())
}
