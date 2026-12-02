use std::io;
fn main() {
    // Vector 
    //Definition
    let mut v: Vec<i32> = Vec::new();
    let a = vec!([1, 2, 3]);
    v.push(1);
    v.push(3);
    v.push(7);
    println!("Display vector a : {a:?}");

    // Indexing and reading elements
    println!("Diplaying vector v : {v:?}");
    let second: &i32 = &v[1];
    println!("Second element is {second}.");
    
    let first: Option<&i32> = v.get(0);
    match first {
        Some(first) => println!("First element is : {first}."),
        None => println!("There is no first element."),
    }

    //Exercise - 1
    let mut number = String::new();
    println!("Enter the number of integers : ");
    io::stdin().read_line(&mut number).expect("Failed to take the number");
    
    let count: usize = number.trim().parse().expect("Enter a valid number");

    let mut num_list: Vec<i32> = Vec::new();
    for i in 1..=count {
        let mut input = String::new();
        println!("Enter the number to add to the list : ");
        io::stdin().read_line(&mut input).expect("Failed to add this number.");
        let mut parsed_num = input.trim().parse().expect("Enter a valid number.");
        num_list.push(parsed_num)
    }
    println!("The list of numbers are : {num_list:?}");
    println!("Pushing is done successfully.");

    // Exercise - 2


    // Exercise - 3
}
