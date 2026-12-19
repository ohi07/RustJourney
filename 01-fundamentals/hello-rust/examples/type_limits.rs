use std::mem::size_of;

fn main() {
    println!("Integer Limits");

    println!("i8: {} to {}", i8::MIN, i8::MAX);
    println!("u8: {} to {}", u8::MIN, u8::MAX);

    println!("i16: {} to {}", i16::MIN, i16::MAX);
    println!("u16: {} to {}", u16::MIN, u16::MAX);

    println!("i32: {} to {}", i32::MIN, i32::MAX);
    println!("u32: {} to {}", u32::MIN, u32::MAX);

    println!("\nMemory Usage");

    println!("i8: {} bytes", size_of::<i8>());
    println!("i32: {} bytes", size_of::<i32>());
    println!("i64: {} bytes", size_of::<i64>());
    println!("f64: {} bytes", size_of::<f64>());
    println!("bool: {} bytes", size_of::<bool>());
    println!("char: {} bytes", size_of::<char>());
    println!("usize: {} bytes", size_of::<usize>());
}
