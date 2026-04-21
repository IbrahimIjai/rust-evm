use evm_core::interpreter::State;
use primitive_types::U256;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: evm-cli <bytecode_hex>");
        std::process::exit(1);
    }

    let bytecode_hex = &args[1];
    let bytecode = hex::decode(bytecode_hex.trim_start_matches("0x"))?;

    println!("Running Bytecode: {}", bytecode_hex);
    
    // Initialize state with some default gas
    let mut state = State::new(
        U256::zero(), 
        bytecode, 
        100_000, 
        U256::zero(), 
        vec![]
    );

    match state.run() {
        Ok(_) => {
            println!("Execution Successful!");
            println!("--- Final Stack ---");
            let stack = state.stack.get_stack();
            if stack.is_empty() {
                println!("<empty>");
            } else {
                for (i, val) in stack.iter().rev().enumerate() {
                    println!("{}: 0x{:x} ({})", i, val, val);
                }
            }
            println!("--- Remaining Gas ---");
            println!("{}", state.gas_left);
        }
        Err(e) => {
            eprintln!("Execution Failed: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
