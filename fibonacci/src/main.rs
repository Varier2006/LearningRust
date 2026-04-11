use std::io;
fn main() {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let mut fib : [u32;2] = [0, 1];
        let mut temp : u32;
        for _ in 0..input {
            temp = fib[0] + fib[1];
            fib[0] = fib[1];
            fib[1] = temp;
        }
        println!("{}\n", fib[1]);
    }
}
