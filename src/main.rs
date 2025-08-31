use std::io;

fn main() {
    let mut f_temp = String::new();

    println!("Enter your temperature in Fahrenheit: \n");
    
    io::stdin()
        .read_line(&mut f_temp)
        .expect("Failed to read line");

    let f_temp: f64 = f_temp.trim().parse::<f64>().expect("Must be a float!");

    println!("\nYour temperature you selected was: {}\n", f_temp);
    let c_temp: f64 = ((&f_temp - 32.0) * (5.0/9.0)).into();
    println!("Your final temperature is: {} in Celsius\n", c_temp);
    println!("Thank you! Goodbye!\n")
}
