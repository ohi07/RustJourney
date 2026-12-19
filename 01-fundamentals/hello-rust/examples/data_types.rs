fn main() {
    let temperature: i32 = -10;
    let quantity: u32 = 100;
    let price: f64 = 99.99;
    let available: bool = true;
    let grade: char = 'A';
    let name: &str = "Ohi";

    println!("Temperature: {temperature}");
    println!("Quantity: {quantity}");
    println!("Price: {price}");
    println!("Available: {available}");
    println!("Grade: {grade}");
    println!("Name: {name}");

    // Tuple
    let student = ("Ohi", 3.21, true);

    println!("Student name: {}", student.0);
    println!("CGPA: {}", student.1);

    // Array
    let marks: [i32; 5] = [80, 85, 90, 95, 100];

    println!("First mark: {}", marks[0]);
    println!("All marks: {:?}", marks);
}
