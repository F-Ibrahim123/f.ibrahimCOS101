use std::io::Read;
use std::io;
fn main() {
    let mut input = String::new();
    println!("Welcome");
    println!("What is your level of access? Please enter");
    println!(" 1 for Administrator\n 2 for Project manager\n 3 for Employees\n 4 for Customer\n 5 for Vendor");
    io::stdin().read_line(&mut input).expect("Failed to read");
    let input:i32 = input.trim().parse().expect("Invalid input");
    match input {
        1 => {
            println!("Access granted");    
            let  file = std::fs::File::open("globacom_dbase.sql");
            let mut contents = String::new();
            file.expect("failed  to read files").read_to_string(&mut contents).unwrap();
            print!("{}",contents);
        }
        2 => {
            println!("Access granted");    
            let file = std::fs::File::open("project_tb.sql");
            let mut contents = String::new();
            file.expect("failed  to read files").read_to_string(&mut contents).unwrap();
            print!("{}",contents);
        }
        3 => {
            println!("Access granted");    
            let  file = std::fs::File::open("department_tb.sql");
            let mut contents = String::new();
            file.expect("failed  to read files").read_to_string(&mut contents).unwrap();// opening file based on access
            print!("{}",contents);
        }
        4 => {
            println!("Access granted");    
            let  file = std::fs::File::open("customer_tb.sql");
            let mut contents = String::new();
            file.expect("failed  to read files").read_to_string(&mut contents).unwrap();// opening file based on access
            print!("{}",contents);
        }
        5 => {
            println!("Access granted");    
            let  file = std::fs::File::open("dataplan_tb.sql");
            let mut contents = String::new();
            file.expect("failed  to read files").read_to_string(&mut contents).unwrap();// opening file based on access
            print!("{}",contents);
        }
        _ => {
            println!("Access failed");
        }
    }
}


