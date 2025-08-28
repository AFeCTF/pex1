use crate::pex::{Input, Output};

mod pex;

fn transaction(mut input: Input, output: &mut Output) {
    /* SOLUTION */
    let op = input.read().unwrap();
    let a = i16::from_le_bytes([input.read().unwrap(), input.read().unwrap()]);
    let b = i16::from_le_bytes([input.read().unwrap(), input.read().unwrap()]);
    
    let res = match op {
        b'+' => a + b,
        b'-' => a - b,
        b'*' => a * b,
        b'/' => a / b,
        _ => 0
    };
    
    let out = res.to_le_bytes();
    
    output.write(out[0]);
    output.write(out[1]);
    /* END SOLUTION */
}

fn main() {
    pex::run(transaction);
}
