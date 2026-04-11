use std::io;
fn main() {

    'outer:loop {
        let mut value = String::new();

        println!("Please input a value you wish to convert:");
        io::stdin()
            .read_line(&mut value)
            .expect("Failed to read line");
        let value: i32 = match value.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        loop {
            let mut unit = String::new();
            println!("Please input the unit you wish to convert to:");
            io::stdin()
                .read_line(&mut unit)
                .expect("Failed to read line");
            let unit: &str = unit.trim();
            if unit == "C" {
                println!("{} degrees Fahrenheit is {} degrees Celsius\n", value, (value - 32) * 5 / 9);
                continue 'outer;
            } else if unit == "F" {
                println!("{} degrees Celsius is {} degrees Fahrenheit\n", value, (value * 9 / 5) + 32);
                continue 'outer;
            } else {
                println!("Invalid unit, only C and F are supported.\n");
                continue;
            }
        }

    }
}
