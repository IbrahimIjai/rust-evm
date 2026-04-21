use primitive_types::U256;

fn main() {
    let value = U256::from(0x42);
    let mut bytes = [0u8; 32];
    // Testing the compiler's claim
    // value.to_big_endian(&mut bytes);
}
