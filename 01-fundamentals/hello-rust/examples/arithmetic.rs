fn main() {
    let a: i32 = 10;
    let b: i32 = 3;

    println!("Addition: {}", a + b);
    println!("Subtraction: {}", a - b);
    println!("Multiplication: {}", a * b);
    println!("Integer division: {}", a / b);
    println!("Remainder: {}", a % b);

    let result = a as f64 / b as f64;

    println!("Float division: {result}");
    println!("Rounded result: {result:.2}");

    let price: f64 = 99.99;
    let converted = price as i32;

    println!("Converted price: {converted}");
}
