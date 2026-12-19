use std::f64::consts::PI;

fn main() {
    // Problem 1 — Circle calculator
    println!("--- Problem 1: Circle Calculator ---");
    let radius: f64 = 7.5;
    let area = PI * radius.powi(2);
    let circumference = 2.0 * PI * radius;

    println!("Area: {area:.2}");
    println!("Circumference: {circumference:.2}\n");

    // Problem 2 — Temperature converter
    println!("--- Problem 2: Temperature Converter ---");
    let celsius: f64 = 37.0;
    let fahrenheit = celsius * (9.0 / 5.0) + 32.0;

    println!("{fahrenheit:.2}°F\n");

    // Problem 3 — Student average
    println!("--- Problem 3: Student Average ---");
    let marks = [85, 92, 78, 88, 94];
    let total: i32 = marks[0] + marks[1] + marks[2] + marks[3] + marks[4];
    let average = total as f64 / marks.len() as f64;

    println!("Total: {total}");
    println!("Average: {average:.2}\n");

    // Problem 4 — Time converter
    println!("--- Problem 4: Time Converter ---");
    let total_seconds = 10_000;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    println!("{hours} hours {minutes} minutes {seconds} seconds\n");

    // Problem 5 — Shopping calculator
    println!("--- Problem 5: Shopping Calculator ---");
    let price: f64 = 1250.0;
    let quantity: f64 = 3.0;
    let discount_rate: f64 = 0.10;
    let vat_rate: f64 = 0.15;

    let subtotal = price * quantity;
    let discount = subtotal * discount_rate;
    let discounted_price = subtotal - discount;
    let vat = discounted_price * vat_rate;
    let final_amount = discounted_price + vat;

    println!("Subtotal: {subtotal:.2}");
    println!("Discount: {discount:.2}");
    println!("VAT: {vat:.2}");
    println!("Final amount: {final_amount:.2}");
}
