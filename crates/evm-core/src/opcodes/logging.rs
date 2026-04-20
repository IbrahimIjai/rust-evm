use crate::interpreter::{RunState, Log};
use crate::errors::EvmError;

fn calc_gas(topic_count: usize, size: usize) -> u64 {
    // Tutorial: 375 * topic_count + 8 * size
    (375 * topic_count as u64) + (8 * size as u64)
}

pub fn log(state: &mut RunState, num_topics: usize) -> Result<(), EvmError> {
    let offset = state.stack.pop()?.as_usize();
    let size = state.stack.pop()?.as_usize();
    
    let mut topics = Vec::with_capacity(num_topics);
    for _ in 0..num_topics {
        topics.push(state.stack.pop()?);
    }
    
    let data = state.memory.access(offset, size);
    state.logs.push(Log { data, topics });
    
    let gas = calc_gas(num_topics, size);
    state.consume_gas(gas);
    
    state.pc += 1;
    Ok(())
}
