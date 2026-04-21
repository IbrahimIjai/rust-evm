use thiserror::Error;

#[derive(Debug, Error)]
pub enum EvmError {
    #[error("stack overflow — pushed beyond 1024 items")]
    StackOverflow,

    #[error("stack underflow — popped empty stack")]
    StackUnderflow,

    #[error("Invalid jump destination: {0}")]
    InvalidJump(usize),

    #[error("Out of gas")]
    OutOfGas,

    #[error("invalid opcode: 0x{0:02x} at PC {1}")]
    InvalidOpcode(u8, usize),

    #[error("out of gas — needed {needed}, had {remaining}")]
    OutOfGasDetailed { needed: u64, remaining: u64 },

    #[error("write protection — SSTORE called in static context")]
    WriteProtection,

    #[error("return data out of bounds")]
    ReturnDataOutOfBounds,

    #[error("memory limit exceeded")]
    MemoryLimitExceeded,
}